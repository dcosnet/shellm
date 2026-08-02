//! Small utility helpers.

use std::path::PathBuf;

/// Pick a file using the best available native dialog. We try (in order):
///   1. `zenity` (GNOME)
///   2. `kdialog` (KDE)
///   3. fall back to `None`
pub async fn pick_file_async() -> Option<PathBuf> {
    tokio::task::spawn_blocking(pick_file_sync).await.ok().flatten()
}

fn pick_file_sync() -> Option<PathBuf> {
    if let Some(p) = crate::data::paths::which("zenity") {
        let out = std::process::Command::new(p)
            .arg("--file-selection")
            .output()
            .ok()?;
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
        return None;
    }
    if let Some(p) = crate::data::paths::which("kdialog") {
        let out = std::process::Command::new(p)
            .arg("--getopenfilename")
            .arg(".")
            .output()
            .ok()?;
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
        return None;
    }
    None
}

/// Open a URL in the user's default browser.
pub fn open_url(url: &str) {
    let _ = open::that(url);
}
