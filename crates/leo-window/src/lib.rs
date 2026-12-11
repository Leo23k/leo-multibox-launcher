//! Quản lý cửa sổ của các instance: liệt kê theo PID, xếp lưới/cột/tầng,
//! gắn tên, focus, và di chuyển về vị trí đã lưu.

use leo_core::WindowRect;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawWindow {
    pub hwnd: isize,
    pub pid: u32,
    pub title: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub minimized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrangeMode {
    Grid,
    Columns,
    Cascade,
}

/// Tính vị trí cho `n` cửa sổ trong vùng làm việc `area` (thuần toán học, dễ test).
pub fn layout_rects(n: usize, mode: ArrangeMode, area: WindowRect) -> Vec<WindowRect> {
    if n == 0 {
        return Vec::new();
    }
    match mode {
        ArrangeMode::Grid | ArrangeMode::Columns => {
            let cols = if mode == ArrangeMode::Columns {
                n
            } else {
                (n as f64).sqrt().ceil() as usize
            };
            let rows = n.div_ceil(cols);
            let w = area.width / cols as i32;
            let h = area.height / rows as i32;
            (0..n)
                .map(|i| WindowRect {
                    x: area.x + (i % cols) as i32 * w,
                    y: area.y + (i / cols) as i32 * h,
                    width: w,
                    height: h,
                })
                .collect()
        }
        ArrangeMode::Cascade => {
            const STEP: i32 = 32;
            let w = area.width * 7 / 10;
            let h = area.height * 7 / 10;
            let max_steps = ((area.height - h).min(area.width - w) / STEP).max(1) as usize;
            (0..n)
                .map(|i| {
                    let k = (i % max_steps) as i32;
                    WindowRect { x: area.x + k * STEP, y: area.y + k * STEP, width: w, height: h }
                })
                .collect()
        }
    }
}

/// Tiền tố tiêu đề dạng `[Tên instance] `.
pub fn tagged_title(tag: &str, title: &str) -> String {
    let prefix = format!("[{tag}] ");
    if title.starts_with(&prefix) {
        title.to_string()
    } else {
        format!("{prefix}{title}")
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::collections::HashSet;
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    struct Ctx<'a> {
        pids: &'a HashSet<u32>,
        out: Vec<RawWindow>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
        let ctx = &mut *(lp as *mut Ctx);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if !ctx.pids.contains(&pid)
            || IsWindowVisible(hwnd) == 0
            || !GetWindow(hwnd, GW_OWNER).is_null()
        {
            return 1;
        }
        let title = window_title(hwnd);
        if title.is_empty() {
            return 1;
        }
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut r);
        ctx.out.push(RawWindow {
            hwnd: hwnd as isize,
            pid,
            title,
            x: r.left,
            y: r.top,
            width: r.right - r.left,
            height: r.bottom - r.top,
            minimized: IsIconic(hwnd) != 0,
        });
        1
    }

    unsafe fn window_title(hwnd: HWND) -> String {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    fn h(hwnd: isize) -> HWND {
        hwnd as HWND
    }

    /// Cửa sổ chính (hiện, không có owner, có tiêu đề) của các PID cho trước.
    pub fn windows_for_pids(pids: &HashSet<u32>) -> Vec<RawWindow> {
        if pids.is_empty() {
            return Vec::new();
        }
        let mut ctx = Ctx { pids, out: Vec::new() };
        // SAFETY: ctx sống suốt lời gọi EnumWindows (đồng bộ).
        unsafe {
            EnumWindows(Some(enum_cb), &mut ctx as *mut Ctx as LPARAM);
        }
        ctx.out
    }

    pub fn is_window(hwnd: isize) -> bool {
        unsafe { IsWindow(h(hwnd)) != 0 }
    }

    pub fn work_area() -> WindowRect {
        let mut r: RECT = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut RECT as *mut _, 0)
        };
        if ok == 0 {
            return WindowRect { x: 0, y: 0, width: 1920, height: 1040 };
        }
        WindowRect { x: r.left, y: r.top, width: r.right - r.left, height: r.bottom - r.top }
    }

    pub fn move_window(hwnd: isize, r: WindowRect) -> bool {
        if !is_window(hwnd) {
            return false;
        }
        unsafe {
            if IsIconic(h(hwnd)) != 0 {
                ShowWindow(h(hwnd), SW_RESTORE);
            }
            SetWindowPos(
                h(hwnd),
                std::ptr::null_mut(),
                r.x,
                r.y,
                r.width,
                r.height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            ) != 0
        }
    }

    pub fn focus(hwnd: isize) -> bool {
        if !is_window(hwnd) {
            return false;
        }
        unsafe {
            if IsIconic(h(hwnd)) != 0 {
                ShowWindow(h(hwnd), SW_RESTORE);
            }
            SetForegroundWindow(h(hwnd)) != 0
        }
    }

    /// PID của cửa sổ đang được người dùng chọn (foreground).
    pub fn foreground_pid() -> Option<u32> {
        unsafe {
            let w = GetForegroundWindow();
            if w.is_null() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(w, &mut pid);
            (pid != 0).then_some(pid)
        }
    }

    pub fn minimize(hwnd: isize) -> bool {
        if !is_window(hwnd) {
            return false;
        }
        unsafe { ShowWindow(h(hwnd), SW_MINIMIZE) != 0 || IsIconic(h(hwnd)) != 0 }
    }

    pub fn set_title(hwnd: isize, title: &str) -> bool {
        if !is_window(hwnd) {
            return false;
        }
        let w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { SetWindowTextW(h(hwnd), w.as_ptr()) != 0 }
    }
}

#[cfg(windows)]
pub use win::*;

/// Xếp các cửa sổ theo `mode` trong vùng làm việc của màn hình chính. Trả về số cửa sổ đã xếp.
#[cfg(windows)]
pub fn arrange(hwnds: &[isize], mode: ArrangeMode) -> usize {
    layout_rects(hwnds.len(), mode, work_area())
        .into_iter()
        .zip(hwnds)
        .filter(|(r, &w)| move_window(w, *r))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: WindowRect = WindowRect { x: 0, y: 0, width: 1920, height: 1040 };

    #[test]
    fn grid_layout() {
        let r = layout_rects(4, ArrangeMode::Grid, AREA);
        assert_eq!(r.len(), 4);
        assert_eq!(r[3], WindowRect { x: 960, y: 520, width: 960, height: 520 });
        let r = layout_rects(3, ArrangeMode::Grid, AREA);
        assert_eq!(r[2], WindowRect { x: 0, y: 520, width: 960, height: 520 });
    }

    #[test]
    fn columns_and_cascade() {
        let r = layout_rects(3, ArrangeMode::Columns, AREA);
        assert_eq!(r[2].x, 1280);
        assert_eq!(r[2].height, 1040);
        let r = layout_rects(2, ArrangeMode::Cascade, AREA);
        assert_eq!(r[1].x - r[0].x, 32);
        assert!(layout_rects(0, ArrangeMode::Grid, AREA).is_empty());
    }

    #[test]
    fn tagging_is_idempotent() {
        let t = tagged_title("Acc 1", "Game");
        assert_eq!(t, "[Acc 1] Game");
        assert_eq!(tagged_title("Acc 1", &t), t);
    }

    #[cfg(windows)]
    #[test]
    fn work_area_is_sane() {
        let a = work_area();
        assert!(a.width > 0 && a.height > 0);
    }
}
