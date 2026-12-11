//! Lấy icon từ file .exe thành data URL PNG (hiển thị trực tiếp, không cần asset protocol).

use std::path::Path;
use std::process::Command;
use std::time::Duration;

pub fn extract_data_url(exe: &str) -> Option<String> {
    if !Path::new(exe).is_file() {
        return None;
    }
    // Đường dẫn được truyền như một tham số riêng, không ghép vào chuỗi lệnh.
    let script = "& { param($p) Add-Type -AssemblyName System.Drawing; \
        $i = [System.Drawing.Icon]::ExtractAssociatedIcon($p); \
        $b = $i.ToBitmap(); $m = New-Object IO.MemoryStream; \
        $b.Save($m, [System.Drawing.Imaging.ImageFormat]::Png); \
        [Convert]::ToBase64String($m.ToArray()) }";
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]).arg(exe);
    let out = leo_sandbox::output_with_timeout(cmd, Duration::from_secs(15)).ok()?;
    let b64 = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let valid = out.status.success()
        && !b64.is_empty()
        && b64.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='));
    valid.then(|| format!("data:image/png;base64,{b64}"))
}
