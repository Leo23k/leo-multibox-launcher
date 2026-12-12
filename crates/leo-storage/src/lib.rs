//! SQLite storage (sqlx). Không lưu mật khẩu hay thông tin đăng nhập.

use leo_core::*;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteRow};
use sqlx::{Row, SqlitePool};
use std::path::Path;
use std::str::FromStr;

fn se(e: sqlx::Error) -> Error {
    Error::Storage(e.to_string())
}

#[derive(Clone)]
pub struct Db {
    pool: SqlitePool,
}

impl Db {
    pub async fn open(path: &Path) -> Result<Self> {
        let opts = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(opts)
            .await
            .map_err(se)?;
        Self::init(pool).await
    }

    pub async fn open_in_memory() -> Result<Self> {
        let opts = SqliteConnectOptions::from_str("sqlite::memory:")
            .map_err(se)?
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opts)
            .await
            .map_err(se)?;
        Self::init(pool).await
    }

    async fn init(pool: SqlitePool) -> Result<Self> {
        let migrator = sqlx::migrate!("./migrations");
        repair_migration_log(&pool, &migrator).await;
        migrator
            .run(&pool)
            .await
            .map_err(|e| Error::Storage(e.to_string()))?;
        Ok(Self { pool })
    }

    // ---------- apps ----------

    pub async fn list_apps(&self) -> Result<Vec<App>> {
        sqlx::query("SELECT * FROM apps ORDER BY name COLLATE NOCASE")
            .map(row_app)
            .fetch_all(&self.pool)
            .await
            .map_err(se)
    }

    pub async fn get_app(&self, id: i64) -> Result<App> {
        sqlx::query("SELECT * FROM apps WHERE id = ?")
            .bind(id)
            .map(row_app)
            .fetch_optional(&self.pool)
            .await
            .map_err(se)?
            .ok_or_else(|| Error::NotFound(format!("app {id}")))
    }

    pub async fn add_app(&self, a: NewApp) -> Result<App> {
        let name = a.name.trim();
        if name.is_empty() {
            return Err(Error::Invalid(t("name must not be empty", "tên không được để trống").into()));
        }
        let id = sqlx::query(
            "INSERT INTO apps (name, exe_path, args, work_dir, category, created_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(name)
        .bind(&a.exe_path)
        .bind(a.args.unwrap_or_default())
        .bind(a.work_dir.filter(|s| !s.is_empty()))
        .bind(a.category.unwrap_or_else(|| "game".into()))
        .bind(now_ts())
        .execute(&self.pool)
        .await
        .map_err(se)?
        .last_insert_rowid();
        self.get_app(id).await
    }

    pub async fn delete_app(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM apps WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(se)?;
        Ok(())
    }

    // ---------- profiles ----------

    pub async fn list_profiles(&self) -> Result<Vec<Profile>> {
        sqlx::query("SELECT * FROM profiles ORDER BY name COLLATE NOCASE")
            .map(row_profile)
            .fetch_all(&self.pool)
            .await
            .map_err(se)
    }

    pub async fn add_profile(&self, p: NewProfile) -> Result<Profile> {
        let name = p.name.trim();
        if name.is_empty() {
            return Err(Error::Invalid(
                t("profile name must not be empty", "tên hồ sơ không được để trống").into(),
            ));
        }
        let color = p.color.unwrap_or_else(|| "#7C5CFF".into());
        let valid_color = color.len() == 7
            && color.starts_with('#')
            && color[1..].chars().all(|c| c.is_ascii_hexdigit());
        if !valid_color {
            return Err(Error::Invalid(t("invalid color", "màu không hợp lệ").into()));
        }
        let row = sqlx::query(
            "INSERT INTO profiles (name, color, notes, created_at) VALUES (?, ?, ?, ?)
             RETURNING *",
        )
        .bind(name)
        .bind(color)
        .bind(p.notes.filter(|s| !s.is_empty()))
        .bind(now_ts())
        .map(row_profile)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(d) if d.is_unique_violation() => {
                Error::Invalid(if is_vietnamese() {
                    format!("hồ sơ \"{name}\" đã tồn tại")
                } else {
                    format!("profile \"{name}\" already exists")
                })
            }
            _ => se(e),
        })?;
        Ok(row)
    }

    pub async fn delete_profile(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM profiles WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(se)?;
        Ok(())
    }

    // ---------- instances ----------

    pub async fn list_instances(&self) -> Result<Vec<Instance>> {
        sqlx::query("SELECT * FROM instances ORDER BY app_id, id")
            .map(row_instance)
            .fetch_all(&self.pool)
            .await
            .map_err(se)
    }

    pub async fn list_instances_for_app(&self, app_id: i64) -> Result<Vec<Instance>> {
        sqlx::query("SELECT * FROM instances WHERE app_id = ? ORDER BY id")
            .bind(app_id)
            .map(row_instance)
            .fetch_all(&self.pool)
            .await
            .map_err(se)
    }

    pub async fn get_instance(&self, id: i64) -> Result<Instance> {
        sqlx::query("SELECT * FROM instances WHERE id = ?")
            .bind(id)
            .map(row_instance)
            .fetch_optional(&self.pool)
            .await
            .map_err(se)?
            .ok_or_else(|| Error::NotFound(format!("instance {id}")))
    }

    /// Tạo instance; tên box được sinh từ id: `box_name(id)`.
    pub async fn create_instance(
        &self,
        n: NewInstance,
        box_name: impl Fn(i64) -> String,
    ) -> Result<Instance> {
        let app = self.get_app(n.app_id).await?;
        let mut tx = self.pool.begin().await.map_err(se)?;
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM instances WHERE app_id = ?")
            .bind(n.app_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(se)?;
        let display = n
            .display_name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{} #{}", app.name, count + 1));
        let id = sqlx::query(
            "INSERT INTO instances (app_id, profile_id, box_name, display_name, preset, created_at)
             VALUES (?, ?, 'tmp_' || hex(randomblob(8)), ?, ?, ?)",
        )
        .bind(n.app_id)
        .bind(n.profile_id)
        .bind(display)
        .bind(n.preset.unwrap_or(BoxPreset::Game).as_str())
        .bind(now_ts())
        .execute(&mut *tx)
        .await
        .map_err(se)?
        .last_insert_rowid();
        sqlx::query("UPDATE instances SET box_name = ? WHERE id = ?")
            .bind(box_name(id))
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(se)?;
        tx.commit().await.map_err(se)?;
        self.get_instance(id).await
    }

    /// Tạo bản ghi cho bản sao của `source`: cùng game, hồ sơ, preset và nhóm thiết bị.
    /// Nhóm thiết bị = nhóm của nguồn, hoặc id của nguồn nếu nguồn chưa có nhóm.
    pub async fn create_clone(
        &self,
        source_id: i64,
        display_name: Option<String>,
        box_name: impl Fn(i64) -> String,
    ) -> Result<Instance> {
        let src = self.get_instance(source_id).await?;
        let group = src.device_group.unwrap_or(src.id);
        let display = display_name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{} ({})", src.display_name, t("copy", "bản sao")));
        let mut tx = self.pool.begin().await.map_err(se)?;
        sqlx::query("UPDATE instances SET device_group = ? WHERE id = ? AND device_group IS NULL")
            .bind(group)
            .bind(src.id)
            .execute(&mut *tx)
            .await
            .map_err(se)?;
        let id = sqlx::query(
            "INSERT INTO instances (app_id, profile_id, box_name, display_name, preset,
                                    auto_restart, eco_enabled, device_group, created_at)
             VALUES (?, ?, 'tmp_' || hex(randomblob(8)), ?, ?, ?, ?, ?, ?)",
        )
        .bind(src.app_id)
        .bind(src.profile_id)
        .bind(display)
        .bind(src.preset.as_str())
        .bind(src.auto_restart as i64)
        .bind(src.eco_enabled as i64)
        .bind(group)
        .bind(now_ts())
        .execute(&mut *tx)
        .await
        .map_err(se)?
        .last_insert_rowid();
        sqlx::query("UPDATE instances SET box_name = ? WHERE id = ?")
            .bind(box_name(id))
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(se)?;
        tx.commit().await.map_err(se)?;
        self.get_instance(id).await
    }

    pub async fn set_instance_eco(&self, id: i64, enabled: bool) -> Result<Instance> {
        sqlx::query("UPDATE instances SET eco_enabled = ? WHERE id = ?")
            .bind(enabled as i64)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(se)?;
        self.get_instance(id).await
    }

    pub async fn delete_instance(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM instances WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(se)?;
        Ok(())
    }

    pub async fn record_run_start(&self, instance_id: i64) -> Result<()> {
        sqlx::query("INSERT INTO instance_runs (instance_id, started_at) VALUES (?, ?)")
            .bind(instance_id)
            .bind(now_ts())
            .execute(&self.pool)
            .await
            .map_err(se)?;
        Ok(())
    }

    // ---------- phase 3 ----------

    pub async fn update_app(&self, id: i64, a: NewApp) -> Result<App> {
        let name = a.name.trim();
        if name.is_empty() {
            return Err(Error::Invalid(t("name must not be empty", "tên không được để trống").into()));
        }
        let n = sqlx::query(
            "UPDATE apps SET name = ?, exe_path = ?, args = ?, work_dir = ?, category = ? WHERE id = ?",
        )
        .bind(name)
        .bind(&a.exe_path)
        .bind(a.args.unwrap_or_default())
        .bind(a.work_dir.filter(|s| !s.is_empty()))
        .bind(a.category.unwrap_or_else(|| "game".into()))
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(se)?
        .rows_affected();
        if n == 0 {
            return Err(Error::NotFound(format!("app {id}")));
        }
        self.get_app(id).await
    }

    pub async fn set_app_icon(&self, id: i64, icon: Option<&str>) -> Result<()> {
        sqlx::query("UPDATE apps SET icon_path = ? WHERE id = ?")
            .bind(icon)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(se)?;
        Ok(())
    }

    pub async fn update_instance(&self, id: i64, u: InstanceUpdate) -> Result<Instance> {
        let name = u.display_name.trim();
        if name.is_empty() {
            return Err(Error::Invalid(
                t("instance name must not be empty", "tên instance không được để trống").into(),
            ));
        }
        let n = sqlx::query(
            "UPDATE instances SET display_name = ?, profile_id = ?, auto_restart = ? WHERE id = ?",
        )
        .bind(name)
        .bind(u.profile_id)
        .bind(u.auto_restart as i64)
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(se)?
        .rows_affected();
        if n == 0 {
            return Err(Error::NotFound(format!("instance {id}")));
        }
        self.get_instance(id).await
    }

    /// Đóng lượt chạy đang mở gần nhất của instance.
    pub async fn record_run_stop(&self, instance_id: i64) -> Result<()> {
        sqlx::query(
            "UPDATE instance_runs SET stopped_at = ? WHERE id = (
                SELECT id FROM instance_runs WHERE instance_id = ? AND stopped_at IS NULL
                ORDER BY id DESC LIMIT 1)",
        )
        .bind(now_ts())
        .bind(instance_id)
        .execute(&self.pool)
        .await
        .map_err(se)?;
        Ok(())
    }

    pub async fn get_layout(&self, instance_id: i64) -> Result<Option<WindowRect>> {
        let json: Option<String> =
            sqlx::query_scalar("SELECT window_layout_json FROM instances WHERE id = ?")
                .bind(instance_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(se)?
                .flatten();
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()))
    }

    pub async fn set_layout(&self, instance_id: i64, rect: WindowRect) -> Result<()> {
        let json = serde_json::to_string(&rect).map_err(|e| Error::Storage(e.to_string()))?;
        sqlx::query("UPDATE instances SET window_layout_json = ? WHERE id = ?")
            .bind(json)
            .bind(instance_id)
            .execute(&self.pool)
            .await
            .map_err(se)?;
        Ok(())
    }

    pub async fn get_settings(&self) -> Result<Settings> {
        let v: Option<String> = sqlx::query_scalar("SELECT value FROM settings WHERE key = 'app'")
            .fetch_optional(&self.pool)
            .await
            .map_err(se)?;
        Ok(v.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    pub async fn save_settings(&self, s: &Settings) -> Result<()> {
        s.validate()?;
        let json = serde_json::to_string(s).map_err(|e| Error::Storage(e.to_string()))?;
        sqlx::query(
            "INSERT INTO settings (key, value) VALUES ('app', ?)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        )
        .bind(json)
        .execute(&self.pool)
        .await
        .map_err(se)?;
        Ok(())
    }
}

/// Sửa trạng thái lệch: cột của migration 2 đã có nhưng `_sqlx_migrations` không ghi nhận
/// (gặp trên máy người dùng) — nếu không, migration chạy lại và lỗi "duplicate column".
async fn repair_migration_log(pool: &SqlitePool, migrator: &sqlx::migrate::Migrator) {
    let has_log: bool = sqlx::query_scalar(
        "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='_sqlx_migrations'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(false);
    if !has_log {
        return;
    }
    let has_col: bool = sqlx::query_scalar(
        "SELECT COUNT(*) > 0 FROM pragma_table_info('instances') WHERE name='device_group'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(false);
    let logged: bool =
        sqlx::query_scalar("SELECT COUNT(*) > 0 FROM _sqlx_migrations WHERE version = 2")
            .fetch_one(pool)
            .await
            .unwrap_or(true);
    if !has_col || logged {
        return;
    }
    // Có thể chỉ chạy được một nửa: bổ sung cột còn thiếu trước khi ghi nhận.
    let has_eco: bool = sqlx::query_scalar(
        "SELECT COUNT(*) > 0 FROM pragma_table_info('instances') WHERE name='eco_enabled'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(true);
    if !has_eco {
        let _ = sqlx::query("ALTER TABLE instances ADD COLUMN eco_enabled INTEGER NOT NULL DEFAULT 1")
            .execute(pool)
            .await;
    }
    if let Some(m) = migrator.iter().find(|m| m.version == 2) {
        let r = sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, installed_on, success, checksum, execution_time)
             VALUES (?, ?, CURRENT_TIMESTAMP, 1, ?, 0)",
        )
        .bind(m.version)
        .bind(m.description.as_ref())
        .bind(m.checksum.as_ref())
        .execute(pool)
        .await;
        tracing::warn!(ok = r.is_ok(), "repaired missing migration 2 record");
    }
}

fn row_app(r: SqliteRow) -> App {
    App {
        id: r.get("id"),
        name: r.get("name"),
        exe_path: r.get("exe_path"),
        args: r.get("args"),
        work_dir: r.get("work_dir"),
        icon_path: r.get("icon_path"),
        category: r.get("category"),
        created_at: r.get("created_at"),
    }
}

fn row_profile(r: SqliteRow) -> Profile {
    Profile {
        id: r.get("id"),
        name: r.get("name"),
        color: r.get("color"),
        notes: r.get("notes"),
        created_at: r.get("created_at"),
    }
}

fn row_instance(r: SqliteRow) -> Instance {
    Instance {
        id: r.get("id"),
        app_id: r.get("app_id"),
        profile_id: r.get("profile_id"),
        box_name: r.get("box_name"),
        display_name: r.get("display_name"),
        preset: BoxPreset::parse(r.get::<&str, _>("preset")),
        auto_restart: r.get::<i64, _>("auto_restart") != 0,
        created_at: r.get("created_at"),
        device_group: r.get("device_group"),
        eco_enabled: r.get::<i64, _>("eco_enabled") != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_app(name: &str) -> NewApp {
        NewApp {
            name: name.into(),
            exe_path: "C:/Games/x.exe".into(),
            args: None,
            work_dir: None,
            category: None,
        }
    }

    #[tokio::test]
    async fn app_instance_profile_flow() {
        let db = Db::open_in_memory().await.unwrap();
        let app = db.add_app(new_app("Game A")).await.unwrap();
        let prof = db
            .add_profile(NewProfile { name: "Main".into(), color: None, notes: None })
            .await
            .unwrap();
        assert!(db
            .add_profile(NewProfile { name: "Main".into(), color: None, notes: None })
            .await
            .is_err());

        let mk = |_| NewInstance {
            app_id: app.id,
            profile_id: Some(prof.id),
            display_name: None,
            preset: Some(BoxPreset::GameNoNet),
        };
        let i1 = db.create_instance(mk(()), |id| format!("LeoMB_{id}")).await.unwrap();
        let i2 = db.create_instance(mk(()), |id| format!("LeoMB_{id}")).await.unwrap();
        assert_eq!(i1.box_name, format!("LeoMB_{}", i1.id));
        assert_eq!(i2.display_name, "Game A #2");
        assert_eq!(i1.preset, BoxPreset::GameNoNet);

        db.delete_profile(prof.id).await.unwrap();
        assert_eq!(db.get_instance(i1.id).await.unwrap().profile_id, None);

        db.delete_app(app.id).await.unwrap();
        assert!(db.list_instances().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn phase3_updates_layout_settings() {
        let db = Db::open_in_memory().await.unwrap();
        let app = db.add_app(new_app("A")).await.unwrap();
        let app = db
            .update_app(app.id, NewApp { name: "B".into(), ..new_app("x") })
            .await
            .unwrap();
        assert_eq!(app.name, "B");
        db.set_app_icon(app.id, Some("data:image/png;base64,AA")).await.unwrap();
        assert!(db.get_app(app.id).await.unwrap().icon_path.is_some());

        let i = db
            .create_instance(
                NewInstance { app_id: app.id, profile_id: None, display_name: None, preset: None },
                |id| format!("LeoMB_{id}"),
            )
            .await
            .unwrap();
        let i = db
            .update_instance(i.id, InstanceUpdate { display_name: "Acc 1".into(), profile_id: None, auto_restart: true })
            .await
            .unwrap();
        assert!(i.auto_restart);
        assert_eq!(i.display_name, "Acc 1");

        let r = WindowRect { x: 1, y: 2, width: 800, height: 600 };
        db.set_layout(i.id, r).await.unwrap();
        assert_eq!(db.get_layout(i.id).await.unwrap(), Some(r));

        db.record_run_start(i.id).await.unwrap();
        db.record_run_stop(i.id).await.unwrap();

        assert_eq!(db.get_settings().await.unwrap(), Settings::default());
        let s = Settings { launch_delay_ms: 1000, ..Settings::default() };
        db.save_settings(&s).await.unwrap();
        assert_eq!(db.get_settings().await.unwrap(), s);
        assert!(db.save_settings(&Settings { launch_delay_ms: 99_999, ..s }).await.is_err());
    }

    #[tokio::test]
    async fn clones_share_device_group() {
        let db = Db::open_in_memory().await.unwrap();
        let app = db.add_app(new_app("ROK")).await.unwrap();
        let bx = |id| format!("LeoMB_{id}");
        let a = db
            .create_instance(
                NewInstance { app_id: app.id, profile_id: None, display_name: Some("acc 1".into()), preset: None },
                bx,
            )
            .await
            .unwrap();
        assert_eq!(a.device_group, None);
        assert!(a.eco_enabled);
        let b = db.create_clone(a.id, None, bx).await.unwrap();
        let c = db.create_clone(b.id, Some("acc 3".into()), bx).await.unwrap();
        let a = db.get_instance(a.id).await.unwrap();
        assert_eq!(a.device_group, Some(a.id));
        assert_eq!(b.device_group, Some(a.id));
        assert_eq!(c.device_group, Some(a.id));
        assert_eq!(b.display_name, "acc 1 (copy)");
        assert_ne!(b.box_name, a.box_name);
        assert!(!db.set_instance_eco(c.id, false).await.unwrap().eco_enabled);
    }

    /// Nâng cấp từ cơ sở dữ liệu của bản 0.1.x (chỉ có migration 1) giữ nguyên dữ liệu.
    #[tokio::test]
    async fn upgrades_from_v01_schema() {
        let path = std::env::temp_dir().join(format!("leo-upg-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let opts = sqlx::sqlite::SqliteConnectOptions::new().filename(&path).create_if_missing(true);
            let pool = SqlitePoolOptions::new().connect_with(opts).await.unwrap();
            let mut m = sqlx::migrate!("./migrations");
            m.migrations = std::borrow::Cow::Owned(m.migrations.iter().filter(|x| x.version == 1).cloned().collect());
            m.run(&pool).await.unwrap();
            sqlx::query("INSERT INTO apps (name, exe_path, category, created_at) VALUES ('ROK', 'C:\\x.exe', 'game', 0)")
                .execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO instances (app_id, box_name, display_name, preset, auto_restart, created_at) VALUES (1, 'LeoMB_1', 'a', 'game', 0, 0)")
                .execute(&pool).await.unwrap();
            pool.close().await;
        }
        let db = Db::open(&path).await.unwrap();
        assert_eq!(db.list_apps().await.unwrap().len(), 1);
        let i = &db.list_instances().await.unwrap()[0];
        assert!(i.eco_enabled && i.device_group.is_none());
        drop(db);
        // Mở lại lần nữa vẫn ổn.
        drop(Db::open(&path).await.unwrap());
        let _ = std::fs::remove_file(&path);
    }

    /// Cột đã thêm một nửa (device_group có, eco_enabled chưa) và chưa ghi nhận.
    #[tokio::test]
    async fn repairs_half_applied_migration() {
        let path = std::env::temp_dir().join(format!("leo-half-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let opts = sqlx::sqlite::SqliteConnectOptions::new().filename(&path).create_if_missing(true);
            let pool = SqlitePoolOptions::new().connect_with(opts).await.unwrap();
            let mut m = sqlx::migrate!("./migrations");
            m.migrations = std::borrow::Cow::Owned(m.migrations.iter().filter(|x| x.version == 1).cloned().collect());
            m.run(&pool).await.unwrap();
            sqlx::query("ALTER TABLE instances ADD COLUMN device_group INTEGER").execute(&pool).await.unwrap();
            pool.close().await;
        }
        let db = Db::open(&path).await.expect("must self-repair");
        assert!(db.list_instances().await.unwrap().is_empty());
        drop(db);
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn repairs_unrecorded_migration() {
        let path = std::env::temp_dir().join(format!("leo-repair-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        drop(Db::open(&path).await.unwrap());
        {
            let opts = sqlx::sqlite::SqliteConnectOptions::new().filename(&path);
            let pool = SqlitePoolOptions::new().connect_with(opts).await.unwrap();
            sqlx::query("DELETE FROM _sqlx_migrations WHERE version = 2").execute(&pool).await.unwrap();
            pool.close().await;
        }
        let db = Db::open(&path).await.expect("must self-repair");
        assert!(db.list_instances().await.unwrap().is_empty());
        drop(db);
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn rejects_bad_input() {
        let db = Db::open_in_memory().await.unwrap();
        assert!(db.add_app(new_app("  ")).await.is_err());
        assert!(db
            .add_profile(NewProfile { name: "x".into(), color: Some("red".into()), notes: None })
            .await
            .is_err());
    }
}
