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
    /// Đang ở chế độ tiết kiệm (do monitor của app đặt).
    pub eco: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricsSnapshot {
    pub instances: Vec<InstanceMetrics>,
    pub system_cpu: f32,
    pub system_mem_used_mb: f64,
    pub system_mem_total_mb: f64,
    pub system_mem_available_mb: f64,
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
                    eco: false,
                }
            })
            .collect();

        MetricsSnapshot {
            instances,
            system_cpu: round1(self.sys.global_cpu_usage()),
            system_mem_used_mb: round1f(self.sys.used_memory() as f64 / MIB),
            system_mem_total_mb: round1f(self.sys.total_memory() as f64 / MIB),
            system_mem_available_mb: round1f(self.sys.available_memory() as f64 / MIB),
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

/// Chế độ tiết kiệm cho tiến trình chạy nền: EcoQoS (Windows 11), ưu tiên bộ nhớ thấp
/// và ưu tiên CPU thấp hơn bình thường. `on = false` trả mọi thứ về mặc định.
/// Chỉ dùng API chính thức của Windows, không đụng vào bộ nhớ của game.
#[cfg(windows)]
pub fn set_eco(pids: &[u32], on: bool) -> usize {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::*;
    let mut ok = 0;
    for &pid in pids {
        // SAFETY: handle được kiểm tra null và luôn được đóng; struct truyền đúng kích thước.
        unsafe {
            let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
            if h.is_null() {
                continue;
            }
            let throttle = PROCESS_POWER_THROTTLING_STATE {
                Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
                ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
                StateMask: if on { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 },
            };
            SetProcessInformation(
                h,
                ProcessPowerThrottling,
                &throttle as *const _ as *const c_void,
                std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            );
            let mem = MEMORY_PRIORITY_INFORMATION {
                MemoryPriority: if on { MEMORY_PRIORITY_LOW } else { MEMORY_PRIORITY_NORMAL },
            };
            SetProcessInformation(
                h,
                ProcessMemoryPriority,
                &mem as *const _ as *const c_void,
                std::mem::size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
            );
            let class = if on { BELOW_NORMAL_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS };
            if SetPriorityClass(h, class) != 0 {
                ok += 1;
            }
            CloseHandle(h);
        }
    }
    ok
}

/// Đẩy phần RAM không dùng của tiến trình ra file trang (EmptyWorkingSet).
/// Game có thể khựng một chút khi được dùng lại. Trả về số tiến trình đã xử lý.
#[cfg(windows)]
pub fn trim_working_set(pids: &[u32]) -> usize {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    };
    let mut ok = 0;
    for &pid in pids {
        // SAFETY: handle được kiểm tra null và luôn được đóng.
        unsafe {
            let h = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                continue;
            }
            if K32EmptyWorkingSet(h) != 0 {
                ok += 1;
            }
            CloseHandle(h);
        }
    }
    ok
}

#[cfg(not(windows))]
pub fn set_eco(_pids: &[u32], _on: bool) -> usize {
    0
}

#[cfg(not(windows))]
pub fn trim_working_set(_pids: &[u32]) -> usize {
    0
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
        assert!(snap.system_mem_available_mb > 0.0);
    }

    #[cfg(windows)]
    #[test]
    fn eco_and_trim_on_child_process() {
        let mut child = std::process::Command::new("cmd")
            .args(["/C", "ping -n 5 127.0.0.1 >NUL"])
            .spawn()
            .unwrap();
        let pid = child.id();
        assert_eq!(set_eco(&[pid], true), 1);
        assert_eq!(trim_working_set(&[pid]), 1);
        assert_eq!(set_eco(&[pid], false), 1);
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(set_eco(&[u32::MAX - 7], true), 0);
    }
}
