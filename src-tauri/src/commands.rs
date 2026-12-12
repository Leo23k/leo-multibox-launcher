//! Lớp command mỏng: validate input, gọi storage / sandbox engine / process / window.

use crate::{icon, lock, AppState};
use leo_core::*;
use leo_sandbox::{box_name_for, installer, SandboxEngine, SandboxStatus};
use leo_window::{ArrangeMode, RawWindow};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager, State};

type CmdResult<T> = std::result::Result<T, Error>;

/// Lệnh hệ thống là blocking (spawn process) → chạy ngoài async runtime.
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T> + Send + 'static,
) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| Error::Sandbox(e.to_string()))?
}

fn engine(s: &AppState) -> Arc<dyn SandboxEngine> {
    s.engine.clone()
}

// ---------- sandboxie ----------

#[tauri::command]
pub async fn sandbox_status(state: State<'_, AppState>) -> CmdResult<SandboxStatus> {
    let e = engine(&state);
    blocking(move || Ok(e.status())).await
}

/// Phiên bản Sandboxie-Plus đóng gói kèm launcher (nếu có).
#[tauri::command]
pub async fn bundled_sandboxie(state: State<'_, AppState>) -> CmdResult<Option<String>> {
    let dir = state.sandboxie_bundle.clone();
    blocking(move || Ok(installer::load_bundle(&dir)?.map(|(m, _)| m.version))).await
}

/// Cài Sandboxie-Plus từ bản đóng gói kèm (Windows hiện UAC), rồi dò lại engine.
#[tauri::command]
pub async fn install_sandboxie(state: State<'_, AppState>) -> CmdResult<SandboxStatus> {
    let dir = state.sandboxie_bundle.clone();
    let e = engine(&state);
    blocking(move || {
        let (m, path) = installer::load_bundle(&dir)?.ok_or_else(|| {
            Error::Sandbox(
                t(
                    "this build does not include the Sandboxie-Plus installer",
                    "bản build này không kèm installer Sandboxie-Plus",
                )
                .into(),
            )
        })?;
        installer::install(&m, &path)?;
        e.refresh();
        Ok(e.status())
    })
    .await
}

// ---------- apps ----------

#[tauri::command]
pub async fn list_apps(state: State<'_, AppState>) -> CmdResult<Vec<App>> {
    state.db.list_apps().await
}

async fn refresh_icon(state: &AppState, app: &App) {
    let exe = app.exe_path.clone();
    let url = tauri::async_runtime::spawn_blocking(move || icon::extract_data_url(&exe))
        .await
        .ok()
        .flatten();
    if let Err(e) = state.db.set_app_icon(app.id, url.as_deref()).await {
        tracing::warn!(%e, "set_app_icon");
    }
}

/// Lấy bù icon cho game chưa có (ví dụ game thêm bằng bản cũ bị lỗi đường dẫn có dấu cách).
pub(crate) async fn backfill_icons(app: AppHandle) {
    let state = app.state::<AppState>();
    let Ok(apps) = state.db.list_apps().await else { return };
    for a in apps.into_iter().filter(|a| a.icon_path.is_none()) {
        refresh_icon(&state, &a).await;
    }
}

#[tauri::command]
pub async fn add_app(state: State<'_, AppState>, mut input: NewApp) -> CmdResult<App> {
    input.exe_path = normalize_exe_path(&input.exe_path);
    validate_exe_path(&input.exe_path)?;
    let app = state.db.add_app(input).await?;
    refresh_icon(&state, &app).await;
    state.db.get_app(app.id).await
}

#[tauri::command]
pub async fn update_app(state: State<'_, AppState>, id: i64, mut input: NewApp) -> CmdResult<App> {
    input.exe_path = normalize_exe_path(&input.exe_path);
    validate_exe_path(&input.exe_path)?;
    let old = state.db.get_app(id).await?;
    let app = state.db.update_app(id, input).await?;
    if old.exe_path != app.exe_path || app.icon_path.is_none() {
        refresh_icon(&state, &app).await;
    }
    state.db.get_app(id).await
}

#[tauri::command]
pub async fn remove_app(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    let boxes: Vec<String> = state
        .db
        .list_instances_for_app(id)
        .await?
        .into_iter()
        .map(|i| i.box_name)
        .collect();
    // Xoá bản ghi trước (instance xoá theo cascade) để monitor ngừng hỏi các box này.
    state.db.delete_app(id).await?;
    let e = engine(&state);
    blocking(move || {
        for b in boxes {
            if let Err(err) = e.delete_box(&b) {
                tracing::warn!(%b, %err, "delete_box failed");
            }
        }
        Ok(())
    })
    .await
}

// ---------- profiles ----------

#[tauri::command]
pub async fn list_profiles(state: State<'_, AppState>) -> CmdResult<Vec<Profile>> {
    state.db.list_profiles().await
}

#[tauri::command]
pub async fn add_profile(state: State<'_, AppState>, input: NewProfile) -> CmdResult<Profile> {
    state.db.add_profile(input).await
}

#[tauri::command]
pub async fn remove_profile(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    state.db.delete_profile(id).await
}

// ---------- instances ----------

#[tauri::command]
pub async fn list_instances(state: State<'_, AppState>) -> CmdResult<Vec<Instance>> {
    state.db.list_instances().await
}

#[tauri::command]
pub async fn create_instance(
    state: State<'_, AppState>,
    input: NewInstance,
) -> CmdResult<Instance> {
    let inst = state.db.create_instance(input, box_name_for).await?;
    let e = engine(&state);
    let (name, preset) = (inst.box_name.clone(), inst.preset);
    if let Err(err) = blocking(move || e.create_box(&name, preset)).await {
        // Không để lại bản ghi mồ côi khi tạo sandbox thất bại.
        state.db.delete_instance(inst.id).await?;
        return Err(err);
    }
    Ok(inst)
}

/// Nhân bản instance: chép toàn bộ box (mã thiết bị, phiên đăng nhập, cài đặt) sang box mới.
/// Dùng để chạy nhiều nhân vật của cùng một tài khoản trên "cùng một thiết bị".
#[tauri::command]
pub async fn clone_instance(
    state: State<'_, AppState>,
    id: i64,
    display_name: Option<String>,
) -> CmdResult<Instance> {
    let src = state.db.get_instance(id).await?;
    let e = engine(&state);
    let src_box = src.box_name.clone();
    let running = blocking(move || Ok(!e.list_pids(&src_box)?.is_empty())).await?;
    if running {
        return Err(Error::Invalid(
            t("Stop the instance before cloning", "Hãy dừng instance trước khi nhân bản").into(),
        ));
    }
    let inst = state.db.create_clone(id, display_name, box_name_for).await?;
    let e = engine(&state);
    let (src_box, dst_box, preset) = (src.box_name.clone(), inst.box_name.clone(), inst.preset);
    let res = blocking(move || {
        e.create_box(&dst_box, preset)?;
        let from = e.box_root(&src_box)?;
        let to = e.box_root(&dst_box)?;
        let bytes = leo_sandbox::boxfs::clone_dir(&from, &to)?;
        tracing::info!(%src_box, %dst_box, bytes, "cloned box");
        Ok(())
    })
    .await;
    if let Err(err) = res {
        let e = engine(&state);
        let b = inst.box_name.clone();
        let _ = blocking(move || e.delete_box(&b)).await;
        state.db.delete_instance(inst.id).await?;
        return Err(err);
    }
    Ok(inst)
}

#[tauri::command]
pub async fn set_instance_eco(
    state: State<'_, AppState>,
    id: i64,
    enabled: bool,
) -> CmdResult<Instance> {
    state.db.set_instance_eco(id, enabled).await
}

#[tauri::command]
pub async fn instance_disk_usage(state: State<'_, AppState>) -> CmdResult<Vec<DiskUsage>> {
    let list = state.db.list_instances().await?;
    let e = engine(&state);
    blocking(move || {
        if !e.installed() {
            return Ok(Vec::new());
        }
        Ok(list
            .into_iter()
            .map(|i| {
                let (bytes, junk_bytes) = e
                    .box_root(&i.box_name)
                    .map(|r| leo_sandbox::boxfs::usage(&r))
                    .unwrap_or((0, 0));
                DiskUsage { instance_id: i.id, bytes, junk_bytes }
            })
            .collect())
    })
    .await
}

/// Xoá cache shader, file tạm và log trong box. Chỉ khi instance đã dừng.
#[tauri::command]
pub async fn clean_instance(state: State<'_, AppState>, id: i64) -> CmdResult<u64> {
    let inst = state.db.get_instance(id).await?;
    let e = engine(&state);
    blocking(move || {
        if !e.list_pids(&inst.box_name)?.is_empty() {
            return Err(Error::Invalid(
                t("Stop the instance before cleaning", "Hãy dừng instance trước khi dọn").into(),
            ));
        }
        let root = e.box_root(&inst.box_name)?;
        Ok(leo_sandbox::boxfs::clean(&root))
    })
    .await
}

#[tauri::command]
pub async fn update_instance(
    state: State<'_, AppState>,
    id: i64,
    input: InstanceUpdate,
) -> CmdResult<Instance> {
    state.db.update_instance(id, input).await
}

#[tauri::command]
pub async fn remove_instance(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    let inst = state.db.get_instance(id).await?;
    lock(&state.user_stopped).insert(id);
    // Xoá bản ghi trước để monitor không còn hỏi Start.exe về box đang bị xoá.
    state.db.delete_instance(id).await?;
    lock(&state.low_priority).remove(&id);
    let e = engine(&state);
    blocking(move || e.delete_box(&inst.box_name)).await
}

pub(crate) async fn launch_impl(state: &AppState, inst: Instance) -> CmdResult<()> {
    let app = state.db.get_app(inst.app_id).await?;
    lock(&state.user_stopped).remove(&inst.id);
    let e = engine(state);
    blocking(move || {
        e.run_in_box(
            &inst.box_name,
            &app.exe_path,
            &split_args(&app.args),
            app.work_dir.as_deref(),
        )
    })
    .await?;
    state.db.record_run_start(inst.id).await
}

#[tauri::command]
pub async fn launch_instance(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    let inst = state.db.get_instance(id).await?;
    launch_impl(&state, inst).await
}

async fn stop_impl(state: &AppState, inst: Instance) -> CmdResult<()> {
    lock(&state.user_stopped).insert(inst.id);
    let e = engine(state);
    blocking(move || e.terminate_box(&inst.box_name)).await
}

#[tauri::command]
pub async fn stop_instance(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    let inst = state.db.get_instance(id).await?;
    stop_impl(&state, inst).await
}

/// Khởi chạy lần lượt mọi instance, giãn cách theo cài đặt.
/// Trả về danh sách lỗi thay vì dừng ở lỗi đầu tiên.
pub(crate) async fn launch_all_impl(app: &AppHandle) -> CmdResult<Vec<String>> {
    let state = app.state::<AppState>();
    let delay = state.settings.read().map(|s| s.launch_delay_ms).unwrap_or(400);
    let mut errors = Vec::new();
    for (i, inst) in state.db.list_instances().await?.into_iter().enumerate() {
        if i > 0 && delay > 0 {
            blocking(move || {
                std::thread::sleep(Duration::from_millis(delay));
                Ok(())
            })
            .await?;
        }
        let name = inst.display_name.clone();
        if let Err(e) = launch_impl(&state, inst).await {
            errors.push(format!("{name}: {e}"));
        }
    }
    Ok(errors)
}

#[tauri::command]
pub async fn launch_all(app: AppHandle) -> CmdResult<Vec<String>> {
    launch_all_impl(&app).await
}

/// Chỉ dừng các box của launcher, không dùng /terminate_all.
pub(crate) async fn stop_all_impl(app: &AppHandle) -> CmdResult<()> {
    let state = app.state::<AppState>();
    for inst in state.db.list_instances().await? {
        let (id, name) = (inst.id, inst.box_name.clone());
        if let Err(err) = stop_impl(&state, inst).await {
            tracing::warn!(id, %name, %err, "terminate failed");
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn stop_all(app: AppHandle) -> CmdResult<()> {
    stop_all_impl(&app).await
}

#[tauri::command]
pub async fn instance_statuses(state: State<'_, AppState>) -> CmdResult<Vec<InstanceStatus>> {
    let running = lock(&state.running).clone();
    Ok(state
        .db
        .list_instances()
        .await?
        .into_iter()
        .map(|i| {
            let pids = running.get(&i.id).cloned().unwrap_or_default();
            InstanceStatus { instance_id: i.id, running: !pids.is_empty(), pids }
        })
        .collect())
}

#[tauri::command]
pub async fn set_low_priority(
    state: State<'_, AppState>,
    id: i64,
    enabled: bool,
) -> CmdResult<()> {
    {
        let mut set = lock(&state.low_priority);
        if enabled {
            set.insert(id);
        } else {
            set.remove(&id);
        }
    }
    let pids = lock(&state.running).get(&id).cloned().unwrap_or_default();
    leo_process::set_low_priority(&pids, enabled);
    Ok(())
}

// ---------- windows ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    #[serde(flatten)]
    win: RawWindow,
    instance_id: i64,
}

/// Cửa sổ của các instance đang chạy, sắp theo id instance.
fn instance_windows(state: &AppState) -> Vec<WindowInfo> {
    let running = lock(&state.running).clone();
    let owner: HashMap<u32, i64> = running
        .iter()
        .flat_map(|(id, pids)| pids.iter().map(move |p| (*p, *id)))
        .collect();
    let pids: HashSet<u32> = owner.keys().copied().collect();
    let mut out: Vec<WindowInfo> = leo_window::windows_for_pids(&pids)
        .into_iter()
        .filter_map(|w| owner.get(&w.pid).map(|&id| WindowInfo { win: w, instance_id: id }))
        .collect();
    out.sort_by_key(|w| (w.instance_id, w.win.hwnd));
    out
}

/// Cửa sổ lớn nhất của mỗi instance (thường là cửa sổ game chính).
fn main_windows(state: &AppState) -> HashMap<i64, RawWindow> {
    let mut map: HashMap<i64, RawWindow> = HashMap::new();
    for w in instance_windows(state) {
        let area = |r: &RawWindow| r.width as i64 * r.height as i64;
        match map.get(&w.instance_id) {
            Some(cur) if area(cur) >= area(&w.win) => {}
            _ => {
                map.insert(w.instance_id, w.win);
            }
        }
    }
    map
}

#[tauri::command]
pub async fn list_windows(state: State<'_, AppState>) -> CmdResult<Vec<WindowInfo>> {
    Ok(instance_windows(&state))
}

#[tauri::command]
pub async fn arrange_windows(
    state: State<'_, AppState>,
    mode: ArrangeMode,
    instance_ids: Option<Vec<i64>>,
) -> CmdResult<usize> {
    let mains = main_windows(&state);
    let mut ids: Vec<i64> = match instance_ids {
        Some(v) => v.into_iter().filter(|id| mains.contains_key(id)).collect(),
        None => mains.keys().copied().collect(),
    };
    ids.sort_unstable();
    ids.dedup();
    let hwnds: Vec<isize> = ids.iter().map(|id| mains[id].hwnd).collect();
    Ok(leo_window::arrange(&hwnds, mode))
}

#[tauri::command]
pub async fn focus_instance(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    let w = main_windows(&state)
        .remove(&id)
        .ok_or_else(|| {
            Error::NotFound(t("the instance has no window yet", "instance chưa có cửa sổ nào").into())
        })?;
    leo_window::focus(w.hwnd);
    Ok(())
}

#[tauri::command]
pub async fn tag_window_titles(state: State<'_, AppState>) -> CmdResult<usize> {
    let names: HashMap<i64, String> = state
        .db
        .list_instances()
        .await?
        .into_iter()
        .map(|i| (i.id, i.display_name))
        .collect();
    Ok(instance_windows(&state)
        .into_iter()
        .filter(|w| {
            names.get(&w.instance_id).is_some_and(|n| {
                leo_window::set_title(w.win.hwnd, &leo_window::tagged_title(n, &w.win.title))
            })
        })
        .count())
}

#[tauri::command]
pub async fn save_layout(state: State<'_, AppState>) -> CmdResult<usize> {
    let mut n = 0;
    for (id, w) in main_windows(&state) {
        if w.minimized {
            continue;
        }
        let r = WindowRect { x: w.x, y: w.y, width: w.width, height: w.height };
        state.db.set_layout(id, r).await?;
        n += 1;
    }
    Ok(n)
}

#[tauri::command]
pub async fn restore_layout(state: State<'_, AppState>) -> CmdResult<usize> {
    let mut n = 0;
    for (id, w) in main_windows(&state) {
        if let Some(r) = state.db.get_layout(id).await? {
            if leo_window::move_window(w.hwnd, r) {
                n += 1;
            }
        }
    }
    Ok(n)
}

// ---------- settings ----------

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> CmdResult<Settings> {
    Ok(state.settings.read().map(|s| s.clone()).unwrap_or_default())
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    input: Settings,
) -> CmdResult<Settings> {
    let mut input = input;
    input.sandboxie_dir = input.sandboxie_dir.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(dir) = &input.sandboxie_dir {
        if !std::path::Path::new(dir).join("Start.exe").is_file() {
            return Err(Error::Invalid(
                t(
                    "the folder does not contain Sandboxie-Plus Start.exe",
                    "thư mục không chứa Start.exe của Sandboxie-Plus",
                )
                .into(),
            ));
        }
    }
    state.db.save_settings(&input).await?;

    {
        use tauri_plugin_autostart::ManagerExt;
        let al = app.autolaunch();
        let res = if input.autostart { al.enable() } else { al.disable() };
        if let Err(e) = res {
            tracing::warn!(%e, "autostart");
        }
    }
    let old_dir = state.settings.read().ok().and_then(|s| s.sandboxie_dir.clone());
    if old_dir != input.sandboxie_dir {
        let e = engine(&state);
        let dir = input.sandboxie_dir.clone().map(Into::into);
        blocking(move || {
            e.set_install_dir_override(dir);
            Ok(())
        })
        .await?;
    }
    let lang_changed =
        state.settings.read().map(|s| s.language != input.language).unwrap_or(true);
    leo_core::set_language(&input.language);
    if let Ok(mut s) = state.settings.write() {
        *s = input.clone();
    }
    if lang_changed {
        if let Err(e) = crate::tray::relabel(&app) {
            tracing::warn!(%e, "tray relabel");
        }
    }
    Ok(input)
}

#[tauri::command]
pub async fn open_log_dir(state: State<'_, AppState>) -> CmdResult<()> {
    std::process::Command::new("explorer").arg(&state.log_dir).spawn()?;
    Ok(())
}

/// Quét app/game đã cài trên máy (chỉ đọc).
#[tauri::command]
pub async fn scan_apps() -> CmdResult<Vec<crate::scan::FoundApp>> {
    blocking(crate::scan::scan).await
}

/// Đọc file .exe/.lnk/.url được kéo thả vào cửa sổ.
#[tauri::command]
pub async fn resolve_app_path(path: String) -> CmdResult<crate::scan::FoundApp> {
    blocking(move || crate::scan::resolve(&path)).await
}

/// Chạy game trực tiếp trên máy (ngoài sandbox) để launcher cập nhật bản gốc.
/// Box mới đọc bản gốc này, nên cập nhật một lần là mọi instance mới không phải tải lại.
/// Game trong Program Files cần quyền admin để tự cập nhật nên được chạy kèm yêu cầu UAC.
#[tauri::command]
pub async fn update_base_game(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    let app = state.db.get_app(id).await?;
    validate_exe_path(&app.exe_path)?;
    let exe = app.exe_path.clone();
    let dir = app
        .work_dir
        .clone()
        .filter(|d| std::path::Path::new(d).is_dir())
        .or_else(|| std::path::Path::new(&exe).parent().map(|p| p.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let protected = {
        let l = exe.to_ascii_lowercase();
        ["programfiles", "programfiles(x86)", "programw6432"].iter().any(|v| {
            std::env::var(v).is_ok_and(|p| !p.is_empty() && l.starts_with(&p.to_ascii_lowercase()))
        })
    };
    blocking(move || {
        let mut cmd = std::process::Command::new("powershell");
        let verb = if protected { "-Verb RunAs " } else { "" };
        let script = format!(
            "& {{ Start-Process -FilePath $env:LEO_PATH -WorkingDirectory $env:LEO_DIR {verb}}}"
        );
        cmd.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .env("LEO_PATH", &exe)
            .env("LEO_DIR", &dir);
        let out = leo_sandbox::output_with_timeout(cmd, std::time::Duration::from_secs(120))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            if err.contains("canceled") || err.contains("cancelled") || err.contains("1223") {
                return Err(Error::Invalid(
                    t("you cancelled the administrator prompt", "bạn đã huỷ yêu cầu quyền admin").into(),
                ));
            }
            return Err(Error::Invalid(err.trim().to_string()));
        }
        tracing::info!(%exe, protected, "started base game update outside sandbox");
        Ok(())
    })
    .await
}
