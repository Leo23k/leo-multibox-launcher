//! Đo CPU/RAM theo nhóm PID (mỗi instance = một nhóm) và chỉnh độ ưu tiên tiến trình.
//! Chỉ refresh đúng các PID cần đo để tiết kiệm CPU.

use serde::Serialize;
use sysinfo::{
    CpuRefreshKind, MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind,
    System,
};

const MIB: f64 = 1024.0 * 1024.0;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceMetrics {
    pub instance_id: i64,
    pub running: bool,
    pub pids: Vec<u32>,
    /// % của toàn bộ máy (0–100).
    pub cpu: f32,
    pub mem_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricsSnapshot {
    pub instances: Vec<InstanceMetrics>,
    pub system_cpu: f32,
    pub system_mem_used_mb: f64,
    pub system_mem_total_mb: f64,
    pub launcher_mem_mb: f64,
}

pub struct Monitor {
    sys: System,
    ncpu: f32,
    me: Pid,
}

impl Default for Monitor {
    fn default() -> Self {
        Self::new()
    }
}

impl Monitor {
    pub fn new() -> Self {
        let sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::nothing().with_cpu_usage())
                .with_memory(MemoryRefreshKind::nothing().with_ram()),
        );
        let ncpu = sys.cpus().len().max(1) as f32;
        Self { sys, ncpu, me: Pid::from_u32(std::process::id()) }
    }

    /// `groups`: (instance_id, pids). PID nào đã thoát sẽ bị loại khỏi kết quả.
    pub fn sample(&mut self, groups: &[(i64, Vec<u32>)]) -> MetricsSnapshot {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        let mut wanted: Vec<Pid> =
            groups.iter().flat_map(|(_, p)| p.iter().map(|&x| Pid::from_u32(x))).collect();
        wanted.push(self.me);
        // PID trùng khiến sysinfo coi bản sao là "đã chết" và xoá tiến trình.
        wanted.sort_unstable();
        wanted.dedup();
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&wanted),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );

        let instances = groups
            .iter()
            .map(|(id, pids)| {
                let mut cpu = 0.0;
                let mut mem = 0u64;
                let alive: Vec<u32> = pids
                    .iter()
                    .copied()
                    .filter(|&p| match self.sys.process(Pid::from_u32(p)) {
                        Some(pr) => {
                            cpu += pr.cpu_usage();
                            mem += pr.memory();
                            true
                        }
                        None => false,
                    })
                    .collect();
                InstanceMetrics {
                    instance_id: *id,
                    running: !alive.is_empty(),
                    pids: alive,
                    cpu: round1(cpu / self.ncpu),
                    mem_mb: round1f(mem as f64 / MIB),
                }
            })
            .collect();

        MetricsSnapshot {
            instances,
            system_cpu: round1(self.sys.global_cpu_usage()),
            system_mem_used_mb: round1f(self.sys.used_memory() as f64 / MIB),
            system_mem_total_mb: round1f(self.sys.total_memory() as f64 / MIB),
            launcher_mem_mb: round1f(
                self.sys.process(self.me).map(|p| p.memory()).unwrap_or(0) as f64 / MIB,
            ),
        }
    }
}

fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}
fn round1f(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Đặt độ ưu tiên "thấp hơn bình thường" (hoặc trả về bình thường) cho các PID.
/// Trả về số tiến trình đã chỉnh được.
#[cfg(windows)]
pub fn set_low_priority(pids: &[u32], low: bool) -> usize {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
        PROCESS_SET_INFORMATION,
    };
    let class = if low { BELOW_NORMAL_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS };
    let mut ok = 0;
    for &pid in pids {
        // SAFETY: handle được kiểm tra null và luôn được đóng.
        unsafe {
            let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
            if h.is_null() {
                continue;
            }
            if SetPriorityClass(h, class) != 0 {
                ok += 1;
            }
            CloseHandle(h);
        }
    }
    ok
}

#[cfg(not(windows))]
pub fn set_low_priority(_pids: &[u32], _low: bool) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_own_process_and_drops_dead_pids() {
        let mut m = Monitor::new();
        let me = std::process::id();
        let snap = m.sample(&[(1, vec![me]), (2, vec![u32::MAX - 7])]);
        assert!(snap.instances[0].running);
        assert!(snap.instances[0].mem_mb > 0.0);
        assert!(!snap.instances[1].running);
        assert!(snap.instances[1].pids.is_empty());
        assert!(snap.system_mem_total_mb > 0.0);
        assert!(snap.launcher_mem_mb > 0.0);
    }
}
