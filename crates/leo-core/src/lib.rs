//! Domain models and shared types. No OS-specific code lives here.

use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Không tìm thấy: {0}")]
    NotFound(String),
    #[error("Dữ liệu không hợp lệ: {0}")]
    Invalid(String),
    #[error("Sandbox: {0}")]
    Sandbox(String),
    #[error("Cơ sở dữ liệu: {0}")]
    Storage(String),
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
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
}

impl Default for Settings {
    fn default() -> Self {
        Self { launch_delay_ms: 400, minimize_to_tray: true, autostart: false, sandboxie_dir: None }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<()> {
        if self.launch_delay_ms > 10_000 {
            return Err(Error::Invalid("độ trễ khởi chạy tối đa 10000 ms".into()));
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
pub fn validate_exe_path(path: &str) -> Result<()> {
    let p = std::path::Path::new(path);
    let is_exe = p
        .extension()
        .map(|e| e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);
    if !is_exe {
        return Err(Error::Invalid("chỉ hỗ trợ file .exe".into()));
    }
    if !p.is_file() {
        return Err(Error::Invalid(format!("không tìm thấy file {path}")));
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
    fn rejects_non_exe() {
        assert!(validate_exe_path("C:/foo.txt").is_err());
    }
}
