//! Cài Sandboxie-Plus từ installer chính thức được đóng gói kèm launcher.
//!
//! Thư mục bundle chứa `manifest.json` (tên file, phiên bản, SHA-256) và file installer.
//! Trước khi chạy, hash của installer được đối chiếu với manifest.

use crate::output_with_timeout;
use leo_core::{t, Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const INSTALL_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleManifest {
    pub file: String,
    pub version: String,
    pub sha256: String,
}

/// Đọc manifest; trả về `None` nếu bản build này không kèm installer.
pub fn load_bundle(dir: &Path) -> Result<Option<(BundleManifest, PathBuf)>> {
    let manifest = dir.join("manifest.json");
    if !manifest.is_file() {
        return Ok(None);
    }
    let raw = std::fs::read(&manifest)?;
    // PowerShell 5.1 ghi UTF-8 kèm BOM.
    let raw = raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&raw);
    let m: BundleManifest = serde_json::from_slice(raw)
        .map_err(|e| Error::Invalid(format!("manifest.json: {e}")))?;
    let safe_name = !m.file.is_empty()
        && !m.file.contains(['/', '\\', ':'])
        && m.file.to_ascii_lowercase().ends_with(".exe");
    if !safe_name {
        return Err(Error::Invalid(
            t("manifest.json: invalid file name", "manifest.json: tên file không hợp lệ").into(),
        ));
    }
    let path = dir.join(&m.file);
    Ok(path.is_file().then_some((m, path)))
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Kiểm tra hash rồi chạy installer im lặng với quyền admin (Windows hiện UAC một lần).
pub fn install(m: &BundleManifest, path: &Path) -> Result<()> {
    let actual = sha256_file(path)?;
    if !actual.eq_ignore_ascii_case(m.sha256.trim()) {
        return Err(Error::Sandbox(
            t(
                "Sandboxie-Plus installer SHA-256 mismatch, installation cancelled",
                "installer Sandboxie-Plus không khớp SHA-256, đã huỷ cài đặt",
            )
            .into(),
        ));
    }
    tracing::info!(version = %m.version, "installing Sandboxie-Plus");
    // Installer Inno Setup cần quyền admin: dùng Start-Process -Verb RunAs để Windows hỏi UAC.
    // Đường dẫn đi qua biến môi trường (an toàn với dấu cách, không ghép vào lệnh).
    let script = "& { $p = $env:LEO_PATH; \
        try { $x = Start-Process -FilePath $p -Verb RunAs -Wait -PassThru \
              -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-'; \
              exit $x.ExitCode } \
        catch { [Console]::Error.WriteLine('UAC_CANCELLED'); exit 1223 } }";
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]).env("LEO_PATH", path);
    let out = output_with_timeout(cmd, INSTALL_TIMEOUT)
        .map_err(|e| {
            Error::Sandbox(format!("{}: {e}", t("installing Sandboxie-Plus", "cài Sandboxie-Plus")))
        })?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(1223) => Err(Error::Sandbox(
            t("you cancelled the administrator prompt", "bạn đã huỷ yêu cầu quyền admin").into(),
        )),
        code => Err(Error::Sandbox(format!(
            "{} {code:?}",
            t("Sandboxie-Plus installer exited with code", "installer Sandboxie-Plus kết thúc với mã")
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("leo-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn no_manifest_means_no_bundle() {
        assert!(load_bundle(&tmp("empty")).unwrap().is_none());
    }

    #[test]
    fn reads_manifest_with_bom() {
        let d = tmp("bom");
        std::fs::write(d.join("setup.exe"), b"x").unwrap();
        let mut json = b"\xEF\xBB\xBF".to_vec();
        json.extend_from_slice(br#"{"file":"setup.exe","version":"1.19.1","sha256":"00"}"#);
        std::fs::write(d.join("manifest.json"), json).unwrap();
        assert_eq!(load_bundle(&d).unwrap().unwrap().0.version, "1.19.1");
    }

    #[test]
    fn rejects_path_traversal() {
        let d = tmp("trav");
        std::fs::write(
            d.join("manifest.json"),
            r#"{"file":"..\\evil.exe","version":"1","sha256":"00"}"#,
        )
        .unwrap();
        assert!(load_bundle(&d).is_err());
    }

    #[test]
    fn hash_mismatch_aborts_before_running() {
        let d = tmp("hash");
        let f = d.join("setup.exe");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(
            sha256_file(&f).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let m = BundleManifest { file: "setup.exe".into(), version: "1".into(), sha256: "00".into() };
        assert!(install(&m, &f).is_err());
    }
}
