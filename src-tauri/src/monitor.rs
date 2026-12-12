//! Một tác vụ nền duy nhất: cập nhật PID theo box, đo CPU/RAM, phát event,
//! phát hiện instance thoát và tự chạy lại nếu bật auto-restart.

use crate::{commands, lock, AppState};
use leo_process::Monitor;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Hỏi Sandboxie danh sách PID mỗi N lượt (mỗi lượt gọi Start.exe một lần cho mỗi instance).
const MEMBERSHIP_EVERY: u64 = 3;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Exited {
    instance_id: i64,
    restarted: bool,
}

/// Trạng thái chế độ tiết kiệm của một instance.
struct EcoState {
    bg_since: Instant,
    applied: bool,
    last_trim: Option<Instant>,
}

/// Đẩy RAM lại tối đa mỗi 30 giây cho một instance đang tiết kiệm.
const TRIM_EVERY: Duration = Duration::from_secs(30);

pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut mon = Monitor::new();
        let mut membership: HashMap<i64, Vec<u32>> = HashMap::new();
        let mut eco: HashMap<i64, EcoState> = HashMap::new();
        let mut tick: u64 = 0;
        loop {
            if let Err(e) = step(&app, &mut mon, &mut membership, &mut eco, tick).await {
                tracing::warn!(%e, "monitor step failed");
            }
            tick += 1;
            let visible = app
                .get_webview_window("main")
                .and_then(|w| w.is_visible().ok())
                .unwrap_or(false);
            let secs = if visible { 1 } else { 5 };
            tokio_sleep(Duration::from_secs(secs)).await;
        }
    });
}

async fn tokio_sleep(d: Duration) {
    let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(d)).await;
}

async fn step(
    app: &AppHandle,
    mon: &mut Monitor,
    membership: &mut HashMap<i64, Vec<u32>>,
    eco: &mut HashMap<i64, EcoState>,
    tick: u64,
) -> leo_core::Result<()> {
    let st = app.state::<AppState>();
    let instances = st.db.list_instances().await?;
    membership.retain(|id, _| instances.iter().any(|i| i.id == *id));

    let any_known_running = membership.values().any(|p| !p.is_empty());
    let refresh = tick.is_multiple_of(MEMBERSHIP_EVERY) || (tick.is_multiple_of(2) && !any_known_running);
    if refresh && st.engine.installed() {
        let e = st.engine.clone();
        let names: Vec<(i64, String)> =
            instances.iter().map(|i| (i.id, i.box_name.clone())).collect();
        let fresh = tauri::async_runtime::spawn_blocking(move || {
            names
                .into_iter()
                .map(|(id, b)| (id, e.list_pids(&b).unwrap_or_default()))
                .collect::<HashMap<_, _>>()
        })
        .await
        .unwrap_or_default();
        *membership = fresh;
        let low = lock(&st.low_priority).clone();
        for id in low {
            if let Some(p) = membership.get(&id) {
                leo_process::set_low_priority(p, true);
            }
        }
    }

    let groups: Vec<(i64, Vec<u32>)> = instances
        .iter()
        .map(|i| (i.id, membership.get(&i.id).cloned().unwrap_or_default()))
        .collect();
    let mut snap = mon.sample(&groups);
    apply_eco(&st, &instances, &mut snap, eco);

    // Cập nhật bảng PID và phát hiện instance vừa thoát.
    let mut exited = Vec::new();
    {
        let mut running = lock(&st.running);
        for m in &snap.instances {
            let was = running.get(&m.instance_id).is_some_and(|p| !p.is_empty());
            if was && !m.running {
                exited.push(m.instance_id);
            }
            membership.insert(m.instance_id, m.pids.clone());
            running.insert(m.instance_id, m.pids.clone());
        }
        running.retain(|id, _| instances.iter().any(|i| i.id == *id));
    }
    let _ = app.emit("metrics", &snap);

    for &id in &exited {
        sync_base_after_exit(app, &st, &instances, id).await;
    }
    for id in exited {
        let _ = st.db.record_run_stop(id).await;
        let by_user = lock(&st.user_stopped).remove(&id);
        if by_user {
            continue;
        }
        let Some(inst) = instances.iter().find(|i| i.id == id).cloned() else { continue };
        let restarted = inst.auto_restart && commands::launch_impl(&st, inst).await.is_ok();
        tracing::info!(id, restarted, "instance exited");
        let _ = app.emit("instance-exited", Exited { instance_id: id, restarted });
    }
    Ok(())
}

/// Bật/tắt chế độ tiết kiệm theo cửa sổ đang được chọn.
fn apply_eco(
    st: &AppState,
    instances: &[leo_core::Instance],
    snap: &mut leo_process::MetricsSnapshot,
    eco: &mut HashMap<i64, EcoState>,
) {
    let settings = st.settings.read().map(|s| s.clone()).unwrap_or_default();
    let low_prio = lock(&st.low_priority).clone();
    let fg_pid = leo_window::foreground_pid();
    let ram_low = snap.system_mem_total_mb > 0.0
        && snap.system_mem_available_mb / snap.system_mem_total_mb * 100.0
            < settings.eco_low_ram_percent as f64;
    let now = Instant::now();
    let mut seen = HashSet::new();

    for m in snap.instances.iter_mut() {
        seen.insert(m.instance_id);
        let allowed = settings.eco_enabled
            && instances.iter().any(|i| i.id == m.instance_id && i.eco_enabled);
        let foreground = fg_pid.is_some_and(|p| m.pids.contains(&p));
        if !m.running || !allowed || foreground {
            if let Some(s) = eco.remove(&m.instance_id) {
                if s.applied && m.running {
                    leo_process::set_eco(&m.pids, false);
                    if low_prio.contains(&m.instance_id) {
                        leo_process::set_low_priority(&m.pids, true);
                    }
                }
            }
            continue;
        }
        let s = eco.entry(m.instance_id).or_insert(EcoState {
            bg_since: now,
            applied: false,
            last_trim: None,
        });
        if now.duration_since(s.bg_since) < Duration::from_secs(settings.eco_idle_secs) {
            continue;
        }
        // Áp lại mỗi lượt cũng rẻ và bao luôn PID mới sinh ra trong box.
        leo_process::set_eco(&m.pids, true);
        if !s.applied {
            s.applied = true;
            tracing::info!(id = m.instance_id, "eco on");
            if settings.eco_minimize {
                let pids: HashSet<u32> = m.pids.iter().copied().collect();
                for w in leo_window::windows_for_pids(&pids) {
                    if !w.minimized {
                        leo_window::minimize(w.hwnd);
                    }
                }
            }
        }
        let trim_allowed = !settings.eco_trim_only_when_low_ram || ram_low;
        if trim_allowed && s.last_trim.is_none_or(|t| now.duration_since(t) >= TRIM_EVERY) {
            leo_process::trim_working_set(&m.pids);
            s.last_trim = Some(now);
        }
        m.eco = true;
    }
    eco.retain(|id, _| seen.contains(id));
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BaseSynced {
    app_id: i64,
    files: u64,
    bytes: u64,
    failed: u64,
}

/// Instance vừa tắt: nếu nó đã cập nhật game bên trong box, đưa bản cập nhật về game gốc
/// để instance mới không phải tải lại. Chỉ làm khi không còn instance nào của game đó đang chạy.
async fn sync_base_after_exit(
    app: &AppHandle,
    st: &AppState,
    instances: &[leo_core::Instance],
    id: i64,
) {
    let Some(inst) = instances.iter().find(|i| i.id == id) else { return };
    let others_running = {
        let running = lock(&st.running);
        instances
            .iter()
            .filter(|i| i.app_id == inst.app_id && i.id != id)
            .any(|i| running.get(&i.id).is_some_and(|p| !p.is_empty()))
    };
    if others_running {
        return;
    }
    let Ok(game) = st.db.get_app(inst.app_id).await else { return };
    let host_dir = game
        .work_dir
        .clone()
        .map(std::path::PathBuf::from)
        .filter(|d| d.is_dir())
        .or_else(|| std::path::Path::new(&game.exe_path).parent().map(|p| p.to_path_buf()));
    let Some(host_dir) = host_dir else { return };
    let e = st.engine.clone();
    let box_name = inst.box_name.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        // Chờ tiến trình trong box nhả file hẳn.
        std::thread::sleep(Duration::from_secs(2));
        let root = e.box_root(&box_name).ok()?;
        Some(leo_sandbox::boxfs::sync_up(&root, &host_dir))
    })
    .await
    .ok()
    .flatten();
    if let Some(r) = res.filter(|r| r.files > 0 || r.failed > 0) {
        tracing::info!(id, files = r.files, bytes = r.bytes, failed = r.failed, "synced game update to base");
        let _ = app.emit(
            "base-synced",
            BaseSynced { app_id: inst.app_id, files: r.files, bytes: r.bytes, failed: r.failed },
        );
    }
}
