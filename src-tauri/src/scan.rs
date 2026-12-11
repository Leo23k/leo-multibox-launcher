//! Tìm app/game đã cài trên máy (Steam, Epic, GOG, Start Menu, Desktop, registry) và đọc shortcut.
//! Chỉ đọc, không thay đổi gì trên máy.

use leo_core::{t, Error, Result};
use serde::{Deserialize, Serialize};
use std::process::Command;
use std::time::Duration;

static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
const SCRIPT: &str = include_str!("../scripts/scan.ps1");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundApp {
    pub name: String,
    pub exe: String,
    pub args: Option<String>,
    pub work_dir: Option<String>,
    pub source: String,
    pub icon: Option<String>,
}

fn run(path: Option<&str>, timeout: Duration) -> Result<Vec<FoundApp>> {
    // Script ghi ra file tạm (có BOM để PowerShell 5.1 đọc đúng UTF-8).
    let file = std::env::temp_dir().join(format!("leo-scan-{}-{}.ps1", std::process::id(), SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::write(&file, format!("\u{feff}{SCRIPT}"))?;
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&file)
        .env("LEO_PATH", path.unwrap_or(""));
    let out = leo_sandbox::output_with_timeout(cmd, timeout);
    let _ = std::fs::remove_file(&file);
    let out = out?;
    let text = String::from_utf8_lossy(&out.stdout);
    let json = text.trim();
    if json.is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(json).map_err(|e| {
        Error::Invalid(format!("{}: {e}", t("could not read scan result", "không đọc được kết quả quét")))
    })
}

/// Quét toàn bộ máy. Mất vài giây.
pub fn scan() -> Result<Vec<FoundApp>> {
    run(None, Duration::from_secs(90))
}

/// Đọc một file kéo thả vào (.exe, .lnk, .url).
pub fn resolve(path: &str) -> Result<FoundApp> {
    run(Some(path), Duration::from_secs(20))?.into_iter().next().ok_or_else(|| {
        Error::Invalid(
            t("no runnable .exe found in this file", "không tìm thấy file .exe chạy được trong file này")
                .into(),
        )
    })
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn resolves_shortcut_with_spaces() {
        let dir = std::env::temp_dir().join("leo scan test dir");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("my game.exe");
        std::fs::copy(r"C:\Windows\System32\notepad.exe", &exe).unwrap();
        let lnk = dir.join("My Game.lnk");
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-Command",
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:L); $s.TargetPath=$env:T; $s.Arguments='-x 1'; $s.Save()"])
            .env("L", &lnk).env("T", &exe);
        assert!(c.status().unwrap().success());
        let f = resolve(lnk.to_str().unwrap()).unwrap();
        assert_eq!(f.name, "My Game");
        assert_eq!(f.exe.to_lowercase(), exe.to_str().unwrap().to_lowercase());
        assert_eq!(f.args.as_deref(), Some("-x 1"));
        assert!(f.icon.unwrap().starts_with("data:image/png;base64,"));
        assert!(resolve(r"C:\nope\x.exe").is_err());
    }

    #[test]
    #[ignore]
    fn scans_machine() {
        let list = scan().unwrap();
        for a in &list { eprintln!("{:<12} {:<40} {}", a.source, a.name, a.exe); }
        assert!(!list.is_empty());
    }
}
