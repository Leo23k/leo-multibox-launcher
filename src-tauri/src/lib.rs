mod commands;
mod icon;
mod monitor;
mod scan;
mod tray;

use leo_core::Settings;
use leo_sandbox::{SandboxEngine, SandboxiePlusEngine};
use leo_storage::Db;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use tauri::{Manager, WindowEvent};
use tracing_appender::non_blocking::WorkerGuard;

pub struct AppState {
    pub db: Db,
    pub engine: Arc<dyn SandboxEngine>,
    /// Thư mục chứa installer Sandboxie-Plus đóng gói kèm (resources/sandboxie).
    pub sandboxie_bundle: PathBuf,
    pub log_dir: PathBuf,
    pub settings: RwLock<Settings>,
    /// PID đang chạy của từng instance (do monitor cập nhật).
    pub running: Mutex<HashMap<i64, Vec<u32>>>,
    /// Instance do người dùng chủ động dừng → không coi là "thoát bất thường".
    pub user_stopped: Mutex<HashSet<i64>>,
    /// Instance được đặt ưu tiên CPU thấp (áp dụng lại cho PID mới).
    pub low_priority: Mutex<HashSet<i64>>,
    _log_guard: WorkerGuard,
}

pub(crate) fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn init_logging(dir: &std::path::Path) -> WorkerGuard {
    let appender = tracing_appender::rolling::daily(dir, "leo.log");
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let _ = tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .try_init();
    guard
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let log_dir = app.path().app_log_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            std::fs::create_dir_all(&log_dir)?;
            let guard = init_logging(&log_dir);
            let db_path = data_dir.join("leo.db");
            backup_db_once_per_version(&db_path, &app.package_info().version.to_string());
            let db = match tauri::async_runtime::block_on(Db::open(&db_path)) {
                Ok(db) => db,
                Err(e) => {
                    tracing::error!(%e, "open database");
                    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
                    app.dialog()
                        .message(format!(
                            "{}\n\n{e}\n\n{}",
                            leo_core::t(
                                "Leo MultiBox could not open its data file.",
                                "Leo MultiBox không mở được file dữ liệu."
                            ),
                            data_dir.display()
                        ))
                        .kind(MessageDialogKind::Error)
                        .title("Leo MultiBox")
                        .blocking_show();
                    return Err(e.into());
                }
            };
            let settings = tauri::async_runtime::block_on(db.get_settings())?;
            leo_core::set_language(&settings.language);
            let engine: Arc<dyn SandboxEngine> = Arc::new(SandboxiePlusEngine::new(
                settings.sandboxie_dir.as_ref().map(PathBuf::from),
            ));
            let sandboxie_bundle =
                app.path().resource_dir()?.join("resources").join("sandboxie");
            app.manage(AppState {
                db,
                engine,
                sandboxie_bundle,
                log_dir,
                settings: RwLock::new(settings),
                running: Mutex::new(HashMap::new()),
                user_stopped: Mutex::new(HashSet::new()),
                low_priority: Mutex::new(HashSet::new()),
                _log_guard: guard,
            });

            tray::create(app.handle())?;
            // Tạo cửa sổ SAU khi AppState đã sẵn sàng: nếu tạo sớm (theo config), giao diện
            // có thể gọi lệnh trước khi state được manage và nhận lỗi, hiện thư viện trống.
            let minimized = std::env::args().any(|a| a == "--minimized");
            if let Some(cfg) = app.config().app.windows.iter().find(|w| w.label == "main") {
                let mut cfg = cfg.clone();
                cfg.visible = !minimized;
                tauri::WebviewWindowBuilder::from_config(app.handle(), &cfg)?.build()?;
            }
            monitor::start(app.handle().clone());
            tauri::async_runtime::spawn(commands::backfill_icons(app.handle().clone()));
            tracing::info!("Leo MultiBox started");
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let to_tray = state.settings.read().map(|s| s.minimize_to_tray).unwrap_or(true);
                if to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::sandbox_status,
            commands::bundled_sandboxie,
            commands::install_sandboxie,
            commands::list_apps,
            commands::add_app,
            commands::update_app,
            commands::remove_app,
            commands::list_profiles,
            commands::add_profile,
            commands::remove_profile,
            commands::list_instances,
            commands::create_instance,
            commands::update_instance,
            commands::clone_instance,
            commands::set_instance_eco,
            commands::instance_disk_usage,
            commands::clean_instance,
            commands::scan_apps,
            commands::update_base_game,
            commands::resolve_app_path,
            commands::remove_instance,
            commands::launch_instance,
            commands::stop_instance,
            commands::launch_all,
            commands::stop_all,
            commands::instance_statuses,
            commands::list_windows,
            commands::arrange_windows,
            commands::focus_instance,
            commands::tag_window_titles,
            commands::save_layout,
            commands::restore_layout,
            commands::set_low_priority,
            commands::get_settings,
            commands::update_settings,
            commands::open_log_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Leo MultiBox");
}

/// Sao lưu file dữ liệu một lần cho mỗi phiên bản app (trước khi chạy migration).
fn backup_db_once_per_version(db: &std::path::Path, version: &str) {
    if !db.is_file() {
        return;
    }
    let bak = db.with_file_name(format!("leo.db.v{version}.bak"));
    if bak.exists() {
        return;
    }
    // Đóng gói cả WAL: dùng VACUUM INTO qua file tạm sẽ phức tạp; chép db + wal là đủ để khôi phục.
    let _ = std::fs::copy(db, &bak);
    let wal = db.with_file_name("leo.db-wal");
    if wal.is_file() {
        let _ = std::fs::copy(&wal, bak.with_file_name(format!("leo.db.v{version}.bak-wal")));
    }
}
