//! Điều khiển Sandboxie-Plus qua Start.exe / SbieIni.exe.
//! Engine được trừu tượng hoá bằng trait `SandboxEngine` để sau này có thể thay thế.

use leo_core::{t, BoxPreset, Error, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};

pub mod boxfs;
pub mod installer;

/// Tiền tố tên box do launcher quản lý — không đụng box của người dùng.
pub const BOX_PREFIX: &str = "LeoMB_";

/// Thời gian tối đa cho một lệnh Start.exe / SbieIni.exe.
const TOOL_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxStatus {
    pub installed: bool,
    pub install_dir: Option<String>,
    pub version: Option<String>,
    pub service_running: bool,
    pub driver_running: bool,
}

pub trait SandboxEngine: Send + Sync {
    /// Dò lại thư mục cài đặt (ví dụ sau khi vừa cài Sandboxie-Plus).
    fn refresh(&self);
    /// Đặt thư mục cài đặt thủ công (`None` = tự dò), rồi dò lại.
    fn set_install_dir_override(&self, dir: Option<PathBuf>);
    /// Kiểm tra nhanh (không spawn tiến trình).
    fn installed(&self) -> bool;
    /// Thư mục chứa dữ liệu của box trên ổ đĩa.
    fn box_root(&self, name: &str) -> Result<PathBuf>;
    fn status(&self) -> SandboxStatus;
    fn create_box(&self, name: &str, preset: BoxPreset) -> Result<()>;
    fn delete_box(&self, name: &str) -> Result<()>;
    fn run_in_box(&self, name: &str, exe: &str, args: &[String], work_dir: Option<&str>)
        -> Result<()>;
    fn terminate_box(&self, name: &str) -> Result<()>;
    fn list_pids(&self, name: &str) -> Result<Vec<u32>>;
}

fn read_ini_text(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    if b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE {
        let u: Vec<u16> = b[2..].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        Some(String::from_utf16_lossy(&u))
    } else {
        Some(String::from_utf8_lossy(&b).into_owned())
    }
}

/// Các cặp khoá=giá trị của `[section]` (không phân biệt hoa thường).
pub fn parse_ini_section(text: &str, section: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') && l.ends_with(']') {
            inside = l[1..l.len() - 1].eq_ignore_ascii_case(section);
            continue;
        }
        if inside {
            if let Some((k, v)) = l.split_once('=') {
                out.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
    }
    out
}

pub fn box_name_for(id: i64) -> String {
    format!("{BOX_PREFIX}{id}")
}

/// Tên box hợp lệ: 1–32 ký tự chữ/số/gạch dưới, và phải thuộc launcher.
pub fn validate_box_name(name: &str) -> Result<()> {
    let ok = name.starts_with(BOX_PREFIX)
        && name.len() <= 32
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid(format!("{} {name}", t("invalid sandbox name:", "tên sandbox không hợp lệ:"))))
    }
}

/// Các thiết lập Sandboxie.ini cho từng preset.
fn preset_settings(preset: BoxPreset) -> Vec<(&'static str, &'static str)> {
    let mut v = vec![("Enabled", "y"), ("AutoDelete", "n")];
    match preset {
        BoxPreset::Game | BoxPreset::App => {}
        BoxPreset::GameNoNet => v.push(("ClosedFilePath", "InternetAccessDevices")),
    }
    if preset != BoxPreset::App {
        v.push(("BlockNetworkFiles", "y"));
    }
    v.extend_from_slice(QUIET_SETTINGS);
    v
}

/// Tắt popup thông báo SBIE và viền màu quanh cửa sổ (chỉ tắt thông báo, không đổi chính sách).
const QUIET_SETTINGS: &[(&str, &str)] = &[
    ("NotifyInternetAccessDenied", "n"), // SBIE1307
    ("NotifyStartRunAccessDenied", "n"), // SBIE1308
    ("NotifyImageLoadDenied", "n"),      // SBIE1305
    ("NotifyMsiInstaller", "n"),
    ("NotifyDirectDiskAccess", "n"),     // SBIE1313
    ("NotifyProcessAccessDenied", "n"),  // SBIE2111
    ("BorderColor", "#00FFFF,off,6"),
    // Giống box tạo bằng Sandboxie-Plus: xử lý xoá file/registry kiểu mới.
    ("UseFileDeleteV2", "y"),
    ("UseRegDeleteV2", "y"),
];

const ALL_KEYS: &[&str] = &[
    "Enabled",
    "AutoDelete",
    "ClosedFilePath",
    "BlockNetworkFiles",
    "NotifyInternetAccessDenied",
    "NotifyStartRunAccessDenied",
    "NotifyImageLoadDenied",
    "NotifyMsiInstaller",
    "NotifyDirectDiskAccess",
    "NotifyProcessAccessDenied",
    "BorderColor",
    "UseFileDeleteV2",
    "UseRegDeleteV2",
];

/// Kết quả `/listpids`: dòng đầu là số lượng, mỗi dòng sau là một PID.
pub fn parse_listpids(out: &str) -> Vec<u32> {
    out.lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .skip(1)
        .collect()
}

pub struct SandboxiePlusEngine {
    override_dir: RwLock<Option<PathBuf>>,
    install_dir: RwLock<Option<PathBuf>>,
    /// Cache phiên bản; `None` = chưa đọc.
    version: Mutex<Option<Option<String>>>,
    /// Gọi lệnh tuần tự để tránh ghi Sandboxie.ini đồng thời.
    lock: Mutex<()>,
    /// Box đã được đảm bảo có QUIET_SETTINGS trong phiên này.
    quieted: Mutex<std::collections::HashSet<String>>,
}

impl SandboxiePlusEngine {
    /// Box tạo bằng phiên bản cũ chưa có QUIET_SETTINGS → ghi bổ sung một lần mỗi phiên.
    fn ensure_quiet(&self, name: &str) -> Result<()> {
        if self.quieted.lock().unwrap_or_else(|e| e.into_inner()).contains(name) {
            return Ok(());
        }
        for (k, v) in QUIET_SETTINGS {
            self.ini_set(name, k, Some(v))?;
        }
        self.run_tool("Start.exe", &["/reload"])?;
        self.quieted.lock().unwrap_or_else(|e| e.into_inner()).insert(name.to_string());
        Ok(())
    }

    pub fn new(override_dir: Option<PathBuf>) -> Self {
        let e = Self {
            override_dir: RwLock::new(override_dir),
            install_dir: RwLock::new(None),
            version: Mutex::new(None),
            lock: Mutex::new(()),
            quieted: Mutex::new(Default::default()),
        };
        e.refresh();
        e
    }

    fn dir(&self) -> Option<PathBuf> {
        self.install_dir.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Phiên bản đọc từ SbieSvc.exe (đọc một lần, xoá cache khi refresh).
    fn version(&self) -> Option<String> {
        let mut cache = self.version.lock().unwrap_or_else(|e| e.into_inner());
        if cache.is_none() {
            *cache = Some(self.dir().and_then(|d| file_version(&d.join("SbieSvc.exe"))));
        }
        cache.clone().flatten()
    }

    fn tool(&self, exe: &str) -> Result<PathBuf> {
        let dir = self
            .dir()
            .ok_or_else(|| {
                Error::Sandbox(t("Sandboxie-Plus is not installed", "chưa cài Sandboxie-Plus").into())
            })?;
        Ok(dir.join(exe))
    }

    fn run_tool<S: AsRef<std::ffi::OsStr>>(&self, exe: &str, args: &[S]) -> Result<String> {
        let path = self.tool(exe)?;
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut cmd = Command::new(&path);
        cmd.args(args);
        let out = output_with_timeout(cmd, TOOL_TIMEOUT)
            .map_err(|e| Error::Sandbox(format!("{exe}: {e}")))?;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(Error::Sandbox(format!(
                "{exe} {} ({}): {msg}",
                t("failed", "lỗi"),
                out.status
            )));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Đọc các khoá của một section trong Sandboxie.ini (UTF-16).
    /// `None` = không đọc được file (khi đó coi như box có tồn tại).
    fn ini_section_keys(&self, section: &str) -> Option<Vec<(String, String)>> {
        let mut paths = Vec::new();
        if let Ok(w) = std::env::var("SystemRoot") {
            paths.push(PathBuf::from(w).join("Sandboxie.ini"));
        }
        if let Some(d) = self.dir() {
            paths.push(d.join("Sandboxie.ini"));
        }
        let text = paths.iter().find_map(|p| read_ini_text(p))?;
        Some(parse_ini_section(&text, section))
    }

    /// Box có trong Sandboxie.ini và đang bật. Gọi Start.exe với box không hợp lệ sẽ bật
    /// hộp thoại lỗi "Invalid box name parameter", nên luôn kiểm tra trước.
    fn box_usable(&self, name: &str) -> bool {
        match self.ini_section_keys(name) {
            None => true,
            Some(keys) => keys
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("Enabled") && v.trim().to_ascii_lowercase().starts_with('y')),
        }
    }

    fn ini_set(&self, section: &str, key: &str, value: Option<&str>) -> Result<()> {
        let mut args = vec!["set", section, key];
        if let Some(v) = value {
            args.push(v);
        }
        self.run_tool("SbieIni.exe", &args).map(|_| ())
    }
}

impl SandboxEngine for SandboxiePlusEngine {
    fn refresh(&self) {
        let dir = self
            .override_dir
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .filter(|d| d.join("Start.exe").is_file())
            .or_else(find_install_dir);
        tracing::info!(?dir, "Sandboxie-Plus detect");
        *self.install_dir.write().unwrap_or_else(|e| e.into_inner()) = dir;
        *self.version.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    fn set_install_dir_override(&self, dir: Option<PathBuf>) {
        *self.override_dir.write().unwrap_or_else(|e| e.into_inner()) = dir;
        self.refresh();
    }

    fn installed(&self) -> bool {
        self.dir().is_some()
    }

    fn box_root(&self, name: &str) -> Result<PathBuf> {
        validate_box_name(name)?;
        let query = |section: &str| -> Option<String> {
            let out = self.run_tool("SbieIni.exe", &["query", section, "FileRootPath"]).ok()?;
            out.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_string)
        };
        let template = query(name)
            .or_else(|| query("GlobalSettings"))
            .unwrap_or_else(|| boxfs::DEFAULT_ROOT.to_string());
        Ok(boxfs::expand_root(&template, name))
    }

    fn status(&self) -> SandboxStatus {
        let dir = self.dir();
        SandboxStatus {
            installed: dir.is_some(),
            install_dir: dir.map(|d| d.display().to_string()),
            version: self.version(),
            service_running: service_running("SbieSvc"),
            driver_running: service_running("SbieDrv"),
        }
    }

    fn create_box(&self, name: &str, preset: BoxPreset) -> Result<()> {
        validate_box_name(name)?;
        for (k, v) in preset_settings(preset) {
            self.ini_set(name, k, Some(v))?;
        }
        self.run_tool("Start.exe", &["/reload"])?;
        self.quieted.lock().unwrap_or_else(|e| e.into_inner()).insert(name.to_string());
        Ok(())
    }

    fn delete_box(&self, name: &str) -> Result<()> {
        validate_box_name(name)?;
        if self.box_usable(name) {
            let _ = self.terminate_box(name);
            let _ = self.run_tool("Start.exe", &[format!("/box:{name}"), "delete_sandbox_silent".into()]);
        }
        // Xoá mọi khoá của section (kể cả khoá Sandboxie tự thêm) để section biến mất hẳn.
        let mut keys: Vec<String> = ALL_KEYS.iter().map(|k| k.to_string()).collect();
        if let Some(found) = self.ini_section_keys(name) {
            for (k, _) in found {
                if !keys.iter().any(|x| x.eq_ignore_ascii_case(&k)) {
                    keys.push(k);
                }
            }
        }
        for k in &keys {
            let _ = self.ini_set(name, k, None);
        }
        self.run_tool("Start.exe", &["/reload"])?;
        Ok(())
    }

    fn run_in_box(&self, name: &str, exe: &str, args: &[String], work_dir: Option<&str>)
        -> Result<()> {
        validate_box_name(name)?;
        leo_core::validate_exe_path(exe)?;
        if let Err(e) = self.ensure_quiet(name) {
            tracing::warn!(%e, name, "ensure_quiet");
        }
        let start = self.tool("Start.exe")?;
        let _g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut cmd = Command::new(start);
        cmd.arg(format!("/box:{name}")).arg(exe).args(args);
        let dir = work_dir
            .map(PathBuf::from)
            .or_else(|| Path::new(exe).parent().map(Path::to_path_buf));
        if let Some(d) = dir.filter(|d| d.is_dir()) {
            cmd.current_dir(d);
        }
        hide_window(&mut cmd);
        // Start.exe trả về ngay sau khi khởi chạy chương trình trong box.
        cmd.spawn()?;
        Ok(())
    }

    fn terminate_box(&self, name: &str) -> Result<()> {
        validate_box_name(name)?;
        if !self.box_usable(name) {
            return Ok(());
        }
        self.run_tool("Start.exe", &[format!("/box:{name}"), "/terminate".into()])
            .map(|_| ())
    }

    fn list_pids(&self, name: &str) -> Result<Vec<u32>> {
        validate_box_name(name)?;
        if !self.box_usable(name) {
            return Ok(Vec::new());
        }
        let out = self.run_tool("Start.exe", &[format!("/box:{name}"), "/listpids".into()])?;
        Ok(parse_listpids(&out))
    }
}

/// Chạy lệnh, đọc stdout/stderr, huỷ tiến trình nếu quá thời gian.
pub fn output_with_timeout(mut cmd: Command, timeout: Duration) -> std::io::Result<std::process::Output> {
    hide_window(&mut cmd);
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Đọc pipe ở luồng riêng để tiến trình con không bị kẹt khi buffer đầy.
    let mut so = child.stdout.take();
    let mut se = child.stderr.take();
    let r_out = std::thread::spawn(move || read_all(so.as_mut()));
    let r_err = std::thread::spawn(move || read_all(se.as_mut()));
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                t("timed out", "quá thời gian chờ"),
            ));
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    Ok(std::process::Output {
        status,
        stdout: r_out.join().unwrap_or_default(),
        stderr: r_err.join().unwrap_or_default(),
    })
}

fn read_all<R: std::io::Read>(r: Option<&mut R>) -> Vec<u8> {
    let mut buf = Vec::new();
    if let Some(r) = r {
        let _ = r.read_to_end(&mut buf);
    }
    buf
}

/// Lấy giá trị REG_SZ / REG_EXPAND_SZ bằng `reg query` (không cần thêm crate).
fn reg_query(key: &str, value: &str) -> Option<String> {
    let mut cmd = Command::new("reg");
    cmd.args(["query", key, "/v", value]);
    let out = output_with_timeout(cmd, Duration::from_secs(5)).ok()?;
    if !out.status.success() {
        return None;
    }
    parse_reg_value(&String::from_utf8_lossy(&out.stdout), value)
}

/// Dòng kết quả có dạng: `    ImagePath    REG_EXPAND_SZ    "C:\...\SbieSvc.exe"`.
pub fn parse_reg_value(out: &str, value: &str) -> Option<String> {
    out.lines().find_map(|l| {
        let l = l.trim();
        let rest = l.strip_prefix(value)?.trim_start();
        let (_ty, data) = rest.split_once(char::is_whitespace)?;
        Some(data.trim().to_string())
    })
}

/// Từ ImagePath của dịch vụ SbieSvc suy ra thư mục cài đặt.
pub fn dir_from_image_path(image: &str) -> Option<PathBuf> {
    let s = image.trim();
    let exe = if let Some(rest) = s.strip_prefix('"') {
        rest.split('"').next()?
    } else {
        s.split(" /").next()?.split(" -").next()?
    };
    Path::new(exe.trim()).parent().map(Path::to_path_buf)
}

fn file_version(path: &Path) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    // Đường dẫn đi qua biến môi trường (an toàn với dấu cách, không ghép vào lệnh).
    let mut cmd = Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "(Get-Item -LiteralPath $env:LEO_PATH).VersionInfo.ProductVersion",
    ])
    .env("LEO_PATH", path);
    let out = output_with_timeout(cmd, Duration::from_secs(10)).ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!v.is_empty()).then_some(v)
}

fn find_install_dir() -> Option<PathBuf> {
    let valid = |d: &Path| d.join("Start.exe").is_file() && d.join("SbieIni.exe").is_file();
    if let Some(dir) = reg_query(r"HKLM\SYSTEM\CurrentControlSet\Services\SbieSvc", "ImagePath")
        .as_deref()
        .and_then(dir_from_image_path)
        .filter(|d| valid(d))
    {
        return Some(dir);
    }
    let mut roots = Vec::new();
    for var in ["ProgramW6432", "ProgramFiles"] {
        if let Ok(v) = std::env::var(var) {
            roots.push(PathBuf::from(v));
        }
    }
    roots.push(PathBuf::from(r"C:\Program Files"));
    roots
        .iter()
        .flat_map(|r| [r.join("Sandboxie-Plus"), r.join("Sandboxie")])
        .find(|d| d.join("Start.exe").is_file() && d.join("SbieIni.exe").is_file())
}

fn service_running(name: &str) -> bool {
    let mut cmd = Command::new("sc");
    cmd.args(["query", name]);
    output_with_timeout(cmd, Duration::from_secs(5))
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("RUNNING"))
        .unwrap_or(false)
}

#[cfg(windows)]
fn hide_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_cmd: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ini_section() {
        let ini = "[GlobalSettings]\r\nEnabled=y\r\n\r\n[LeoMB_1]\r\nEnabled=y\r\nRecoverFolder=%Desktop%\r\n[leomb_2]\r\nTemplate=x\r\n";
        let a = parse_ini_section(ini, "LeoMB_1");
        assert_eq!(a.len(), 2);
        assert_eq!(a[1], ("RecoverFolder".into(), "%Desktop%".into()));
        assert_eq!(parse_ini_section(ini, "LeoMB_2"), vec![("Template".into(), "x".into())]);
        assert!(parse_ini_section(ini, "LeoMB_9").is_empty());
    }

    #[test]
    fn box_names() {
        assert_eq!(box_name_for(7), "LeoMB_7");
        assert!(validate_box_name("LeoMB_7").is_ok());
        assert!(validate_box_name("DefaultBox").is_err());
        assert!(validate_box_name("LeoMB_x;rm").is_err());
    }

    #[test]
    fn listpids_parsing() {
        assert_eq!(parse_listpids("2\r\n1234\r\n5678\r\n"), vec![1234, 5678]);
        assert!(parse_listpids("0\r\n").is_empty());
    }

    #[test]
    fn no_net_preset_blocks_internet() {
        assert!(preset_settings(BoxPreset::GameNoNet)
            .contains(&("ClosedFilePath", "InternetAccessDevices")));
    }

    #[test]
    fn every_preset_is_quiet_and_deletable() {
        for p in [BoxPreset::Game, BoxPreset::GameNoNet, BoxPreset::App] {
            let set = preset_settings(p);
            assert!(set.contains(&("NotifyStartRunAccessDenied", "n")));
            assert!(set.contains(&("BorderColor", "#00FFFF,off,6")));
            assert!(set.iter().all(|(k, _)| ALL_KEYS.contains(k)), "{p:?} có key không được dọn khi xoá");
        }
    }

    #[test]
    fn registry_parsing() {
        let out = "\r\nHKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Services\\SbieSvc\r\n    ImagePath    REG_EXPAND_SZ    \"C:\\Program Files\\Sandboxie-Plus\\SbieSvc.exe\"\r\n";
        let v = parse_reg_value(out, "ImagePath").unwrap();
        assert_eq!(
            dir_from_image_path(&v).unwrap(),
            PathBuf::from(r"C:\Program Files\Sandboxie-Plus")
        );
        assert_eq!(
            dir_from_image_path(r"C:\Sbie\SbieSvc.exe /x").unwrap(),
            PathBuf::from(r"C:\Sbie")
        );
    }

    #[test]
    fn timeout_kills_hung_process() {
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", "Start-Sleep -Seconds 30"]);
        let err = output_with_timeout(cmd, Duration::from_millis(300)).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    }

    /// Cần Sandboxie-Plus đã cài: `cargo test -p leo-sandbox -- --ignored`
    #[test]
    #[ignore]
    fn real_sandboxie_roundtrip() {
        let e = SandboxiePlusEngine::new(None);
        assert!(e.status().installed, "Sandboxie-Plus chưa được cài");
        // Thư mục cài nằm trong "Program Files" (có dấu cách).
        assert!(e.status().version.is_some(), "không đọc được phiên bản");
        let name = "LeoMB_test";
        e.create_box(name, BoxPreset::App).unwrap();
        let q = e.run_tool("SbieIni.exe", &["query", name, "BorderColor"]).unwrap();
        assert!(q.contains("off"), "BorderColor chưa được ghi: {q}");
        let notepad = r"C:\Windows\System32\notepad.exe";
        e.run_in_box(name, notepad, &[], None).unwrap();
        std::thread::sleep(Duration::from_secs(2));
        assert!(!e.list_pids(name).unwrap().is_empty(), "không thấy PID trong box");
        let root = e.box_root(name).unwrap();
        assert!(root.join("RegHive").is_file() || root.is_dir(), "box_root sai: {}", root.display());
        e.terminate_box(name).unwrap();
        std::thread::sleep(Duration::from_secs(1));
        assert!(e.list_pids(name).unwrap().is_empty());
        // Nhân bản: chép dữ liệu box (kể cả RegHive) sang box mới rồi chạy được trong đó.
        let clone = "LeoMB_testclone";
        let _ = e.delete_box(clone);
        e.create_box(clone, BoxPreset::App).unwrap();
        let to = e.box_root(clone).unwrap();
        let _ = std::fs::remove_dir_all(&to);
        let bytes = boxfs::clone_dir(&root, &to).unwrap();
        assert!(bytes > 0 && to.join("RegHive").is_file());
        e.run_in_box(clone, notepad, &[], None).unwrap();
        std::thread::sleep(Duration::from_secs(2));
        assert!(!e.list_pids(clone).unwrap().is_empty(), "không chạy được trong box bản sao");
        e.terminate_box(clone).unwrap();
        std::thread::sleep(Duration::from_secs(1));
        e.delete_box(clone).unwrap();
        e.delete_box(name).unwrap();
        assert_eq!(e.ini_section_keys(name), Some(vec![]), "section còn sót");
        assert!(e.list_pids(name).unwrap().is_empty());
        e.terminate_box(name).unwrap();
    }
}
