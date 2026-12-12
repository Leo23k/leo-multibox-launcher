//! Domain models and shared types. No OS-specific code lives here.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------- ngôn ngữ thông báo (mặc định tiếng Anh) ----------

static VIETNAMESE: AtomicBool = AtomicBool::new(false);

/// Đặt ngôn ngữ cho thông báo phía backend: "vi" hoặc bất kỳ giá trị khác = tiếng Anh.
pub fn set_language(lang: &str) {
    VIETNAMESE.store(lang == "vi", Ordering::Relaxed);
}

pub fn is_vietnamese() -> bool {
    VIETNAMESE.load(Ordering::Relaxed)
}

/// Chọn chuỗi theo ngôn ngữ hiện tại.
pub fn t<'a>(en: &'a str, vi: &'a str) -> &'a str {
    if is_vietnamese() {
        vi
    } else {
        en
    }
}

#[derive(Debug)]
pub enum Error {
    NotFound(String),
    Invalid(String),
    Sandbox(String),
    Storage(String),
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotFound(m) => write!(f, "{}: {m}", t("Not found", "Không tìm thấy")),
            Error::Invalid(m) => write!(f, "{}: {m}", t("Invalid input", "Dữ liệu không hợp lệ")),
            Error::Sandbox(m) => write!(f, "Sandbox: {m}"),
            Error::Storage(m) => write!(f, "{}: {m}", t("Database", "Cơ sở dữ liệu")),
            Error::Io(e) => write!(f, "IO: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl Serialize for Error {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub id: i64,
    pub name: String,
    pub exe_path: String,
    pub args: String,
    pub work_dir: Option<String>,
    pub icon_path: Option<String>,
    pub category: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewApp {
    pub name: String,
    pub exe_path: String,
    pub args: Option<String>,
    pub work_dir: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub notes: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProfile {
    pub name: String,
    pub color: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoxPreset {
    /// Game: có mạng, dữ liệu tách biệt.
    Game,
    /// Game bị chặn Internet.
    GameNoNet,
    /// Ứng dụng thường.
    App,
}

impl BoxPreset {
    pub fn as_str(self) -> &'static str {
        match self {
            BoxPreset::Game => "game",
            BoxPreset::GameNoNet => "game_no_net",
            BoxPreset::App => "app",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "game_no_net" => BoxPreset::GameNoNet,
            "app" => BoxPreset::App,
            _ => BoxPreset::Game,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    pub id: i64,
    pub app_id: i64,
    pub profile_id: Option<i64>,
    pub box_name: String,
    pub display_name: String,
    pub preset: BoxPreset,
    pub auto_restart: bool,
    pub created_at: i64,
    /// Các instance cùng giá trị dùng chung mã thiết bị (tạo bằng nhân bản).
    pub device_group: Option<i64>,
    /// Instance có tham gia chế độ tiết kiệm khi chạy nền không.
    pub eco_enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewInstance {
    pub app_id: i64,
    pub profile_id: Option<i64>,
    pub display_name: Option<String>,
    pub preset: Option<BoxPreset>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceUpdate {
    pub display_name: String,
    pub profile_id: Option<i64>,
    pub auto_restart: bool,
}

/// Cài đặt ứng dụng (lưu trong bảng `settings` dưới dạng JSON).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub launch_delay_ms: u64,
    pub minimize_to_tray: bool,
    pub autostart: bool,
    pub sandboxie_dir: Option<String>,
    /// Ngôn ngữ giao diện: "en" (mặc định) hoặc "vi".
    pub language: String,
    /// Chế độ tiết kiệm cho instance chạy nền (mặc định tắt).
    pub eco_enabled: bool,
    pub eco_idle_secs: u64,
    pub eco_trim_only_when_low_ram: bool,
    pub eco_low_ram_percent: u8,
    pub eco_minimize: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_delay_ms: 400,
            minimize_to_tray: true,
            autostart: false,
            sandboxie_dir: None,
            language: "en".into(),
            eco_enabled: false,
            eco_idle_secs: 10,
            eco_trim_only_when_low_ram: true,
            eco_low_ram_percent: 20,
            eco_minimize: false,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<()> {
        if self.launch_delay_ms > 10_000 {
            return Err(Error::Invalid(
                t("launch delay must be at most 10000 ms", "độ trễ khởi chạy tối đa 10000 ms").into(),
            ));
        }
        if !(3..=600).contains(&self.eco_idle_secs) {
            return Err(Error::Invalid(
                t("eco idle time must be 3–600 seconds", "thời gian chờ tiết kiệm phải từ 3 đến 600 giây")
                    .into(),
            ));
        }
        if !(5..=90).contains(&self.eco_low_ram_percent) {
            return Err(Error::Invalid(
                t("free RAM threshold must be 5–90%", "ngưỡng RAM trống phải từ 5% đến 90%").into(),
            ));
        }
        if self.language != "en" && self.language != "vi" {
            return Err(Error::Invalid("language: en | vi".into()));
        }
        Ok(())
    }
}

/// Vị trí cửa sổ đã lưu của một instance.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsage {
    pub instance_id: i64,
    pub bytes: u64,
    pub junk_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceStatus {
    pub instance_id: i64,
    pub running: bool,
    pub pids: Vec<u32>,
}

pub fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Đường dẫn chương trình phải là file .exe đang tồn tại.
/// Nhiều launcher tải bản mới vào thư mục con `update`/`temp` rồi tự thay thế.
/// Nếu người dùng chọn nhầm file tạm đó mà file cùng tên có ở thư mục cha, dùng file ở thư mục cha.
pub fn normalize_exe_path(path: &str) -> String {
    let p = std::path::Path::new(path.trim());
    let (Some(dir), Some(name)) = (p.parent(), p.file_name()) else { return path.to_string() };
    let dir_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
    if matches!(dir_name.as_str(), "update" | "updates" | "temp" | "tmp" | "patch" | "download") {
        if let Some(parent) = dir.parent() {
            let real = parent.join(name);
            if real.is_file() {
                return real.to_string_lossy().into_owned();
            }
        }
    }
    path.to_string()
}

pub fn validate_exe_path(path: &str) -> Result<()> {
    let p = std::path::Path::new(path);
    let is_exe = p
        .extension()
        .map(|e| e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);
    if !is_exe {
        return Err(Error::Invalid(t("only .exe files are supported", "chỉ hỗ trợ file .exe").into()));
    }
    if !p.is_file() {
        return Err(Error::Invalid(format!("{} {path}", t("file not found:", "không tìm thấy file"))));
    }
    Ok(())
}

/// Tách tham số theo khoảng trắng, giữ nguyên phần trong dấu nháy kép.
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut has = false;
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                has = true;
            }
            c if c.is_whitespace() && !quoted => {
                if has {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => {
                cur.push(c);
                has = true;
            }
        }
    }
    if has {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_args_handles_quotes() {
        assert_eq!(
            split_args(r#"-server "my world" -x  "" "#),
            vec!["-server", "my world", "-x", ""]
        );
        assert!(split_args("   ").is_empty());
    }

    #[test]
    fn preset_roundtrip() {
        for p in [BoxPreset::Game, BoxPreset::GameNoNet, BoxPreset::App] {
            assert_eq!(BoxPreset::parse(p.as_str()), p);
        }
    }

    #[test]
    fn language_switch() {
        assert_eq!(t("Stop", "Dừng"), "Stop");
        assert!(Error::NotFound("x".into()).to_string().starts_with("Not found"));
        set_language("vi");
        assert_eq!(t("Stop", "Dừng"), "Dừng");
        assert!(Error::NotFound("x".into()).to_string().starts_with("Không tìm thấy"));
        set_language("en");
        assert!(Settings::default().validate().is_ok());
        assert!(Settings { language: "fr".into(), ..Settings::default() }.validate().is_err());
    }

    #[test]
    fn normalizes_updater_copy() {
        let root = std::env::temp_dir().join(format!("leo-norm-{}", std::process::id()));
        std::fs::create_dir_all(root.join("update")).unwrap();
        std::fs::write(root.join("launcher.exe"), b"x").unwrap();
        std::fs::write(root.join("update").join("launcher.exe"), b"x").unwrap();
        let tmp = root.join("update").join("launcher.exe");
        assert_eq!(normalize_exe_path(tmp.to_str().unwrap()), root.join("launcher.exe").to_string_lossy());
        let real = root.join("launcher.exe");
        assert_eq!(normalize_exe_path(real.to_str().unwrap()), real.to_string_lossy());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_non_exe() {
        assert!(validate_exe_path("C:/foo.txt").is_err());
    }
}
