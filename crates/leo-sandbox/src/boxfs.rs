//! Thao tác trên thư mục dữ liệu của box: nhân bản, đo dung lượng, dọn rác.
//! Chỉ gọi khi không có tiến trình nào chạy trong box.

use leo_core::{t, Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Mở rộng FileRootPath của Sandboxie (`\??\%SystemDrive%\Sandbox\%USER%\%SANDBOX%`).
pub fn expand_root(template: &str, box_name: &str) -> PathBuf {
    let mut s = template.trim().trim_start_matches(r"\??\").to_string();
    let user = std::env::var("USERNAME").unwrap_or_default();
    for (k, v) in [("%SANDBOX%", box_name.to_string()), ("%USER%", user)] {
        s = replace_ci(&s, k, &v);
    }
    // Các biến môi trường còn lại, ví dụ %SystemDrive%.
    while let Some(start) = s.find('%') {
        let Some(len) = s[start + 1..].find('%') else { break };
        let name = &s[start + 1..start + 1 + len];
        let Ok(val) = std::env::var(name) else { break };
        s = format!("{}{}{}", &s[..start], val, &s[start + 2 + len..]);
    }
    PathBuf::from(s)
}

fn replace_ci(s: &str, pat: &str, with: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let p = pat.to_ascii_lowercase();
    let mut out = String::new();
    let mut i = 0;
    while let Some(pos) = lower[i..].find(&p) {
        out.push_str(&s[i..i + pos]);
        out.push_str(with);
        i += pos + p.len();
    }
    out.push_str(&s[i..]);
    out
}

pub const DEFAULT_ROOT: &str = r"\??\%SystemDrive%\Sandbox\%USER%\%SANDBOX%";

/// Chép toàn bộ `src` vào `dst` (dst phải chưa tồn tại hoặc rỗng). Trả về số byte đã chép.
pub fn clone_dir(src: &Path, dst: &Path) -> Result<u64> {
    if !src.is_dir() {
        return Err(Error::Sandbox(
            t(
                "the source instance has no data yet (run it and log in before cloning)",
                "instance nguồn chưa có dữ liệu (hãy chạy và đăng nhập trước khi nhân bản)",
            )
            .into(),
        ));
    }
    if dst.exists() && fs::read_dir(dst)?.next().is_some() {
        return Err(Error::Sandbox(format!(
            "{} {}",
            t("target folder is not empty:", "thư mục đích đã có dữ liệu:"),
            dst.display()
        )));
    }
    copy_rec(src, dst)
}

fn copy_rec(src: &Path, dst: &Path) -> Result<u64> {
    fs::create_dir_all(dst)?;
    let mut total = 0;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            total += copy_rec(&entry.path(), &to)?;
        } else if ty.is_file() {
            total += fs::copy(entry.path(), &to)?;
        }
        // Bỏ qua symlink/junction để không chép ra ngoài box.
    }
    Ok(total)
}

/// Thư mục cache có thể xoá an toàn (tương đối với thư mục box).
const JUNK_DIRS: &[&str] = &[
    r"user\current\AppData\Local\NVIDIA\DXCache",
    r"user\current\AppData\Local\NVIDIA\GLCache",
    r"user\current\AppData\Local\D3DSCache",
    r"user\current\AppData\LocalLow\Intel\ShaderCache",
    r"user\current\AppData\Local\AMD\DxCache",
    r"user\current\AppData\Local\Temp",
    r"user\current\AppData\Local\CrashDumps",
];

/// File log/dump ở bất kỳ đâu trong box.
pub fn is_junk_file(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".log")
        || n.ends_with(".dmp")
        || (n.starts_with("log") && n.ends_with(".txt"))
}

fn walk(dir: &Path, f: &mut dyn FnMut(&Path, u64)) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let Ok(ty) = e.file_type() else { continue };
        if ty.is_dir() {
            walk(&e.path(), f);
        } else if ty.is_file() {
            f(&e.path(), e.metadata().map(|m| m.len()).unwrap_or(0));
        }
    }
}

fn under_junk_dir(root: &Path, p: &Path) -> bool {
    let rel = p.strip_prefix(root).unwrap_or(p).to_string_lossy().to_ascii_lowercase();
    JUNK_DIRS.iter().any(|d| {
        let d = d.to_ascii_lowercase();
        rel == d || rel.starts_with(&(d + "\\"))
    })
}

fn is_junk(root: &Path, p: &Path) -> bool {
    under_junk_dir(root, p)
        || p.file_name().and_then(|n| n.to_str()).is_some_and(is_junk_file)
}

/// (tổng dung lượng, dung lượng rác) của box.
pub fn usage(root: &Path) -> (u64, u64) {
    let (mut total, mut junk) = (0, 0);
    walk(root, &mut |p, len| {
        total += len;
        if is_junk(root, p) {
            junk += len;
        }
    });
    (total, junk)
}

/// Xoá file rác. Trả về số byte đã giải phóng (file đang bị khoá thì bỏ qua).
pub fn clean(root: &Path) -> u64 {
    let mut freed = 0;
    walk(root, &mut |p, len| {
        if is_junk(root, p) && fs::remove_file(p).is_ok() {
            freed += len;
        }
    });
    freed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("leo-boxfs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn expands_default_root() {
        std::env::set_var("USERNAME", "khanh");
        let p = expand_root(DEFAULT_ROOT, "LeoMB_3");
        let s = p.to_string_lossy().to_string();
        assert!(s.ends_with(r"\Sandbox\khanh\LeoMB_3"), "{s}");
        assert!(!s.contains('%') && !s.starts_with(r"\??"), "{s}");
    }

    #[test]
    fn junk_detection() {
        assert!(is_junk_file("limpc.log"));
        assert!(is_junk_file("log-261211.txt"));
        assert!(is_junk_file("log.txt"));
        assert!(!is_junk_file("GameSetting_device"));
        assert!(!is_junk_file("RegHive"));
        assert!(!is_junk_file("acif.dat"));
    }

    #[test]
    fn clone_usage_and_clean() {
        let src = tmp("src");
        let dst = tmp("dst");
        let save = src.join(r"drive\D\Game\save");
        let cache = src.join(r"user\current\AppData\Local\NVIDIA\DXCache");
        fs::create_dir_all(&save).unwrap();
        fs::create_dir_all(&cache).unwrap();
        fs::write(save.join("GameSetting_device"), [1u8; 100]).unwrap();
        fs::write(save.join("log.txt"), [2u8; 50]).unwrap();
        fs::write(cache.join("x.nvph"), [3u8; 30]).unwrap();
        fs::write(src.join("RegHive"), [4u8; 20]).unwrap();

        assert_eq!(clone_dir(&src, &dst).unwrap(), 200);
        assert!(clone_dir(&src, &dst).is_err(), "đích đã có dữ liệu phải bị từ chối");
        assert_eq!(usage(&dst), (200, 80));
        assert_eq!(clean(&dst), 80);
        assert_eq!(usage(&dst), (120, 0));
        assert!(dst.join(r"drive\D\Game\save\GameSetting_device").is_file());
        assert!(dst.join("RegHive").is_file());
        assert!(clone_dir(&tmp("missing"), &tmp("x")).is_err());
    }
}
