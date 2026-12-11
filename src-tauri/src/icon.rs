//! Lấy icon từ file .exe thành data URL PNG (hiển thị trực tiếp, không cần asset protocol).

use std::path::Path;
use std::process::Command;
use std::time::Duration;

pub fn extract_data_url(exe: &str) -> Option<String> {
    if !Path::new(exe).is_file() {
        return None;
    }
    // Đường dẫn đi qua biến môi trường: không ghép vào chuỗi lệnh và không bị
    // PowerShell -Command tách ở dấu cách.
    let script = "& { $p = $env:LEO_PATH; Add-Type -AssemblyName System.Drawing; \
        $i = [System.Drawing.Icon]::ExtractAssociatedIcon($p); \
        $b = $i.ToBitmap(); $m = New-Object IO.MemoryStream; \
        $b.Save($m, [System.Drawing.Imaging.ImageFormat]::Png); \
        [Convert]::ToBase64String($m.ToArray()) }";
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]).env("LEO_PATH", exe);
    let out = leo_sandbox::output_with_timeout(cmd, Duration::from_secs(15)).ok()?;
    let b64 = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let valid = out.status.success()
        && !b64.is_empty()
        && b64.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='));
    valid.then(|| format!("data:image/png;base64,{b64}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn extracts_icon_from_system_exe() {
        let dir = std::env::temp_dir().join("leo icon test dir");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("my game.exe");
        std::fs::copy(r"C:\Windows\System32\notepad.exe", &exe).unwrap();
        let url = super::extract_data_url(exe.to_str().unwrap()).expect("no icon (path with spaces)");
        assert!(url.starts_with("data:image/png;base64,iVBOR"), "{}", &url[..40]);
    }
}
