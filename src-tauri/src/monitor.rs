//! Một tác vụ nền duy nhất: cập nhật PID theo box, đo CPU/RAM, phát event,
//! phát hiện instance thoát và tự chạy lại nếu bật auto-restart.

use crate::{commands, lock, AppState};
use leo_process::Monitor;
use serde::Serialize;
use std::collections::HashMap;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Hỏi Sandboxie danh sách PID mỗi N lượt (mỗi lượt gọi Start.exe một lần cho mỗi instance).
const MEMBERSHIP_EVERY: u64 = 3;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Exited {
    instance_id: i64,
    restarted: bool,
}

pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut mon = Monitor::new();
        let mut membership: HashMap<i64, Vec<u32>> = HashMap::new();
        let mut tick: u64 = 0;
        loop {
            if let Err(e) = step(&app, &mut mon, &mut membership, tick).await {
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
    let snap = mon.sample(&groups);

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
