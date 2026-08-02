//! Dual-pane SCP browser — file operations using `scp` (and `ssh` for remote
//! file ops by default; `sftp -b -` is opt-in via `ScpBackend`).
//!
//! We deliberately shell out to the OpenSSH command-line tools (`ssh`,
//! `scp`, optionally `sftp`) rather than pulling in a Rust SFTP library.
//! This keeps the build light and matches shellm's existing "shell out to
//! ssh tools" pattern.
//!
//! ## Backend choice
//!
//! `ScpBackend::Scp` (default) uses `ssh host -- ls -la` / `mkdir -p` / `rm -rf`
//! for remote file operations and `scp` for transfers. No `sftp` binary is
//! required. Modern `scp` (OpenSSH 9.0+) uses the SFTP protocol under the
//! hood for transfers, so this is effectively "SFTP under the hood" without
//! the separate binary dependency.
//!
//! `ScpBackend::Sftp` (opt-in) uses `sftp -b -` with batch scripts for remote
//! file ops. Required on restricted sshd configs where shell access is
//! disabled but the sftp subsystem is allowed (e.g.
//! `Match User ... ForceCommand internal-sftp`).
//!
//! All operations are blocking (they spawn subprocesses), so callers should
//! run them inside `tokio::task::spawn_blocking`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

pub use crate::data::config::ScpBackend;

/// One entry in a directory listing.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified: String,
    pub permissions: String,
}

impl FileEntry {
    pub fn is_parent(&self) -> bool {
        self.name == ".."
    }

    /// Render size as a human-friendly string (B / KB / MB / GB).
    pub fn display_size(&self) -> String {
        if self.is_dir {
            return String::new();
        }
        let s = self.size;
        if s < 1024 {
            format!("{s} B")
        } else if s < 1024 * 1024 {
            format!("{:.1} KB", s as f64 / 1024.0)
        } else if s < 1024 * 1024 * 1024 {
            format!("{:.1} MB", s as f64 / (1024.0 * 1024.0))
        } else {
            format!("{:.1} GB", s as f64 / (1024.0 * 1024.0 * 1024.0))
        }
    }
}

/// What kind of operation just completed. Used by the message layer to
/// know which listing to refresh after an op.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScpOp {
    Upload,
    Download,
    DeleteLocal,
    DeleteRemote,
    MkdirLocal,
    MkdirRemote,
}

// ====================== Local filesystem ======================

/// List a local directory. Returns entries sorted directories-first then
/// alphabetically. Always prepends a `..` entry (unless we're at the
/// filesystem root).
pub fn list_local(path: &Path) -> Result<Vec<FileEntry>, String> {
    let mut entries: Vec<FileEntry> = Vec::new();

    if path.parent().is_some() {
        entries.push(parent_entry());
    }

    let rd = std::fs::read_dir(path).map_err(|e| format!("read_dir {}: {e}", path.display()))?;
    let mut dirs: Vec<FileEntry> = Vec::new();
    let mut files: Vec<FileEntry> = Vec::new();

    for ent in rd {
        let ent = match ent {
            Ok(e) => e,
            Err(_) => continue,
        };
        let name = ent.file_name().to_string_lossy().into_owned();
        let metadata = match ent.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = metadata.is_dir();
        let is_symlink = metadata.file_type().is_symlink();
        let size = if is_dir { 0 } else { metadata.len() };
        let modified = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|d| chrono::DateTime::<chrono::Utc>::from_timestamp(d.as_secs() as i64, 0))
            .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default();
        let permissions = format_permissions(&metadata);

        let entry = FileEntry {
            name,
            is_dir,
            is_symlink,
            size,
            modified,
            permissions,
        };
        if is_dir {
            dirs.push(entry);
        } else {
            files.push(entry);
        }
    }

    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    entries.extend(dirs);
    entries.extend(files);
    Ok(entries)
}

#[cfg(unix)]
fn format_permissions(metadata: &std::fs::Metadata) -> String {
    use std::os::unix::fs::PermissionsExt;
    let mode = metadata.permissions().mode();
    let mut s = String::with_capacity(10);
    s.push(if metadata.is_dir() { 'd' } else { '-' });
    s.push(if mode & 0o400 != 0 { 'r' } else { '-' });
    s.push(if mode & 0o200 != 0 { 'w' } else { '-' });
    s.push(if mode & 0o100 != 0 { 'x' } else { '-' });
    s.push(if mode & 0o040 != 0 { 'r' } else { '-' });
    s.push(if mode & 0o020 != 0 { 'w' } else { '-' });
    s.push(if mode & 0o010 != 0 { 'x' } else { '-' });
    s.push(if mode & 0o004 != 0 { 'r' } else { '-' });
    s.push(if mode & 0o002 != 0 { 'w' } else { '-' });
    s.push(if mode & 0o001 != 0 { 'x' } else { '-' });
    s
}

#[cfg(not(unix))]
fn format_permissions(_metadata: &std::fs::Metadata) -> String {
    String::new()
}

/// Make a directory on the local filesystem.
pub fn mkdir_local(parent: &Path, name: &str) -> Result<(), String> {
    let target = parent.join(name);
    std::fs::create_dir_all(&target).map_err(|e| format!("mkdir {}: {e}", target.display()))
}

/// Delete a local file or directory (recursively).
pub fn delete_local(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        std::fs::remove_dir_all(path).map_err(|e| format!("rmdir {}: {e}", path.display()))
    } else {
        std::fs::remove_file(path).map_err(|e| format!("rm {}: {e}", path.display()))
    }
}

// ====================== Remote filesystem ======================

/// Build the `user@host` target string used by both `ssh` and `sftp`.
fn remote_target(user: &str, host: &str) -> String {
    format!("{user}@{host}")
}

/// Run an sftp batch session. The batch string is fed to sftp's stdin.
fn run_sftp_batch(host: &str, port: u16, user: &str, batch: &str) -> Result<String, String> {
    let mut cmd = Command::new("sftp");
    cmd.arg("-P").arg(port.to_string());
    cmd.arg("-b").arg("-");
    // -q suppresses the "Connected to..." progress chatter.
    cmd.arg("-q");
    cmd.arg(remote_target(user, host));
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("spawn sftp: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(batch.as_bytes());
    }
    let output = child.wait_with_output().map_err(|e| format!("sftp wait: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "sftp exited with status {}: stderr={stderr}, stdout={stdout}",
            output.status
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Run `ssh -p <port> user@host -- <cmd>`. Returns stdout on success.
fn run_ssh_exec(sshbin: &str, host: &str, port: u16, user: &str, cmd: &str) -> Result<String, String> {
    let out = Command::new(sshbin)
        .arg("-p").arg(port.to_string())
        .arg(remote_target(user, host))
        .arg("--")
        .arg(cmd)
        .output()
        .map_err(|e| format!("spawn ssh: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ssh exited with status {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// List a remote directory.
///
/// Dispatches on `backend`:
/// - `ScpBackend::Scp` (default): `ssh host -- ls -la <path>`
/// - `ScpBackend::Sftp`: `sftp -b -` with `cd <path>\nls -la\nbye`
pub fn list_remote(
    backend: ScpBackend,
    sshbin: &str,
    host: &str,
    port: u16,
    user: &str,
    path: &str,
) -> Result<Vec<FileEntry>, String> {
    match backend {
        ScpBackend::Scp => {
            // Use `ls -la` via ssh. The path is shell-single-quoted so
            // paths with spaces or shell metacharacters survive. The `--`
            // separator before the command protects against paths that
            // start with `-` being interpreted as ls flags.
            let cmd = format!("ls -la -- {}", shell_single_quote(path));
            let output = run_ssh_exec(sshbin, host, port, user, &cmd)?;
            parse_ls_output(&output, "ssh")
        }
        ScpBackend::Sftp => {
            let batch = format!("cd {path}\nls -la\nbye\n");
            let output = run_sftp_batch(host, port, user, &batch)?;
            parse_ls_output(&output, "sftp")
        }
    }
}

/// Parse `ls -la` output from either `ssh host -- ls -la` or `sftp -b -`.
/// The format is essentially the same; only the noise lines we strip
/// differ slightly.
fn parse_ls_output(output: &str, source: &str) -> Result<Vec<FileEntry>, String> {
    let mut dirs: Vec<FileEntry> = Vec::new();
    let mut files: Vec<FileEntry> = Vec::new();
    let mut saw_any = false;

    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // Strip sftp prompt noise.
        if source == "sftp" {
            if line.starts_with("sftp>")
                || line.starts_with("Connected to")
                || line.starts_with("Fetching")
                || line.starts_with("Uploading")
            {
                continue;
            }
        }
        // Both sources emit a `total NNN` summary line — skip it.
        if line.starts_with("total ") {
            continue;
        }
        if let Some(entry) = parse_ls_line(line) {
            saw_any = true;
            if entry.is_dir {
                dirs.push(entry);
            } else {
                files.push(entry);
            }
        }
    }

    if !saw_any {
        return Err(format!(
            "{source} returned no entries (path may not exist or be empty)"
        ));
    }

    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut out: Vec<FileEntry> = Vec::with_capacity(dirs.len() + files.len() + 1);
    out.push(parent_entry());
    out.extend(dirs);
    out.extend(files);
    Ok(out)
}

/// The synthetic `..` parent entry we prepend to every listing.
fn parent_entry() -> FileEntry {
    FileEntry {
        name: "..".to_string(),
        is_dir: true,
        is_symlink: false,
        size: 0,
        modified: String::new(),
        permissions: String::new(),
    }
}

/// Parse one line of `ls -la` output.
fn parse_ls_line(line: &str) -> Option<FileEntry> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 9 {
        return None;
    }
    let perms = parts[0];
    if perms.is_empty() || perms.len() < 10 {
        return None;
    }
    let is_dir = perms.starts_with('d');
    let is_symlink = perms.starts_with('l');

    let size: u64 = parts[4].parse().unwrap_or(0);

    let modified = if parts.len() >= 8 {
        format!("{} {} {}", parts[5], parts[6], parts[7])
    } else {
        String::new()
    };

    let name_start = 8;
    let mut name_parts: Vec<&str> = parts[name_start..].to_vec();
    if is_symlink {
        if let Some(arrow_idx) = name_parts.iter().position(|&s| s == "->") {
            name_parts.truncate(arrow_idx);
        }
    }
    let name = name_parts.join(" ");
    if name.is_empty() || name == "." || name == ".." {
        return None;
    }
    Some(FileEntry {
        name,
        is_dir,
        is_symlink,
        size,
        modified,
        permissions: perms.to_string(),
    })
}

/// Upload a single file (or directory recursively) via `scp`.
pub fn upload(scpbin: &str, host: &str, port: u16, user: &str, local: &Path, remote: &str) -> Result<(), String> {
    let target = format!("{}@{}:{}", user, host, remote);
    let is_dir = local.is_dir();
    let mut cmd = Command::new(scpbin);
    cmd.arg("-P").arg(port.to_string());
    if is_dir {
        cmd.arg("-r");
    }
    cmd.arg(local).arg(&target);
    let out = cmd.output().map_err(|e| format!("spawn scp: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "scp upload failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

/// Download a single file (or directory recursively) via `scp`.
pub fn download(scpbin: &str, host: &str, port: u16, user: &str, remote: &str, local: &Path) -> Result<(), String> {
    let source = format!("{}@{}:{}", user, host, remote);
    let out = Command::new(scpbin)
        .arg("-r")
        .arg("-P").arg(port.to_string())
        .arg(&source)
        .arg(local)
        .output()
        .map_err(|e| format!("spawn scp: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "scp download failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

/// Delete a remote file.
///
/// Dispatches on `backend`:
/// - `ScpBackend::Scp` (default): `ssh host -- rm -f -- <path>`
/// - `ScpBackend::Sftp`: `sftp -b -` with `rm "<path>"`
pub fn delete_remote_file(
    backend: ScpBackend,
    sshbin: &str,
    host: &str,
    port: u16,
    user: &str,
    path: &str,
) -> Result<(), String> {
    match backend {
        ScpBackend::Scp => {
            let cmd = format!("rm -f -- {}", shell_single_quote(path));
            let _ = run_ssh_exec(sshbin, host, port, user, &cmd)?;
        }
        ScpBackend::Sftp => {
            let batch = format!("rm \"{path}\"\nbye\n");
            let _ = run_sftp_batch(host, port, user, &batch)?;
        }
    }
    Ok(())
}

/// Recursively delete a remote directory.
///
/// Dispatches on `backend`:
/// - `ScpBackend::Scp` (default): `ssh host -- rm -rf -- <path>`
/// - `ScpBackend::Sftp`: `sftp -b -` with `rm "<path>"` (OpenSSH ≥ 5.4
///   supports `rm -r` semantics for directories when the path is a dir)
pub fn delete_remote_dir_recursive(
    backend: ScpBackend,
    sshbin: &str,
    host: &str,
    port: u16,
    user: &str,
    path: &str,
) -> Result<(), String> {
    match backend {
        ScpBackend::Scp => {
            let cmd = format!("rm -rf -- {}", shell_single_quote(path));
            let _ = run_ssh_exec(sshbin, host, port, user, &cmd)?;
        }
        ScpBackend::Sftp => {
            let batch = format!("rm \"{path}\"\nbye\n");
            let _ = run_sftp_batch(host, port, user, &batch)?;
        }
    }
    Ok(())
}

/// Make a directory on the remote side.
///
/// Dispatches on `backend`:
/// - `ScpBackend::Scp` (default): `ssh host -- mkdir -p -- <path>`
/// - `ScpBackend::Sftp`: `sftp -b -` with `mkdir "<path>"`
pub fn mkdir_remote(
    backend: ScpBackend,
    sshbin: &str,
    host: &str,
    port: u16,
    user: &str,
    path: &str,
) -> Result<(), String> {
    match backend {
        ScpBackend::Scp => {
            let cmd = format!("mkdir -p -- {}", shell_single_quote(path));
            let _ = run_ssh_exec(sshbin, host, port, user, &cmd)?;
        }
        ScpBackend::Sftp => {
            let batch = format!("mkdir \"{path}\"\nbye\n");
            let _ = run_sftp_batch(host, port, user, &batch)?;
        }
    }
    Ok(())
}

/// Single-quote a string for safe inclusion in a shell command. Replaces
/// any embedded single quote with `'\''` (close, escaped, reopen) and
/// wraps the whole result in single quotes. This is the standard
/// POSIX-shell idiom and is safe against paths containing spaces,
/// semicolons, backticks, `$()`, etc.
fn shell_single_quote(s: &str) -> String {
    let escaped = s.replace('\'', "'\\''");
    format!("'{escaped}'")
}

/// Resolve a child path under `base` on the remote, handling `..` and `.`
/// components the same way a Unix shell would.
pub fn join_remote(base: &str, child: &str) -> String {
    if child == ".." {
        if let Some(idx) = base.rfind('/') {
            if idx == 0 {
                "/".to_string()
            } else {
                base[..idx].to_string()
            }
        } else {
            base.to_string()
        }
    } else if child == "." {
        base.to_string()
    } else if child.starts_with('/') {
        child.to_string()
    } else if base.is_empty() || base == "." {
        child.to_string()
    } else if base.ends_with('/') {
        format!("{base}{child}")
    } else {
        format!("{base}/{child}")
    }
}

/// Resolve a child path under a local `base` directory.
pub fn join_local(base: &Path, child: &str) -> PathBuf {
    if child == ".." {
        base.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| base.to_path_buf())
    } else if child == "." {
        base.to_path_buf()
    } else {
        base.join(child)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_remote_basic() {
        assert_eq!(join_remote("/home/user", "docs"), "/home/user/docs");
        assert_eq!(join_remote("/home/user", ".."), "/home");
        assert_eq!(join_remote("/home/user", "."), "/home/user");
        assert_eq!(join_remote("/home/user", "/etc"), "/etc");
        assert_eq!(join_remote("", "foo"), "foo");
        assert_eq!(join_remote("/home/", "foo"), "/home/foo");
    }

    #[test]
    fn join_local_basic() {
        assert_eq!(
            join_local(Path::new("/home/user"), "docs"),
            PathBuf::from("/home/user/docs")
        );
        assert_eq!(
            join_local(Path::new("/home/user"), ".."),
            PathBuf::from("/home")
        );
    }

    #[test]
    fn parse_ls_line_file() {
        let line = "-rw-r--r--   1 1000  1000    1234 Jan 15 12:34 file.txt";
        let e = parse_ls_line(line).unwrap();
        assert_eq!(e.name, "file.txt");
        assert!(!e.is_dir);
        assert_eq!(e.size, 1234);
        assert_eq!(e.modified, "Jan 15 12:34");
        assert_eq!(e.permissions, "-rw-r--r--");
    }

    #[test]
    fn parse_ls_line_dir() {
        let line = "drwxr-xr-x   2 1000  1000    4096 Jan 15 12:34 subdir";
        let e = parse_ls_line(line).unwrap();
        assert_eq!(e.name, "subdir");
        assert!(e.is_dir);
    }

    #[test]
    fn parse_ls_line_symlink() {
        let line = "lrwxrwxrwx   1 1000  1000       7 Jan 15 12:34 link -> target";
        let e = parse_ls_line(line).unwrap();
        assert_eq!(e.name, "link");
        assert!(e.is_symlink);
    }

    #[test]
    fn parse_ls_line_skips_dot_entries() {
        assert!(parse_ls_line("drwxr-xr-x   2 1000  1000    4096 Jan 15 12:34 .").is_none());
        assert!(parse_ls_line("drwxr-xr-x   2 1000  1000    4096 Jan 15 12:34 ..").is_none());
    }

    #[test]
    fn display_size_formats() {
        let mk = |size: u64, is_dir: bool| FileEntry {
            name: "x".into(),
            is_dir,
            is_symlink: false,
            size,
            modified: String::new(),
            permissions: String::new(),
        };
        assert_eq!(mk(0, false).display_size(), "0 B");
        assert_eq!(mk(1023, false).display_size(), "1023 B");
        assert!(mk(2048, false).display_size().starts_with("2.0 KB"));
        assert!(mk(2 * 1024 * 1024, false).display_size().starts_with("2.0 MB"));
        assert_eq!(mk(4096, true).display_size(), "");
    }

    #[test]
    fn shell_single_quote_simple() {
        assert_eq!(shell_single_quote("hello"), "'hello'");
    }

    #[test]
    fn shell_single_quote_with_space() {
        assert_eq!(shell_single_quote("my file.txt"), "'my file.txt'");
    }

    #[test]
    fn shell_single_quote_with_embedded_quote() {
        // it's a file -> 'it'\''s a file'
        assert_eq!(shell_single_quote("it's a file"), "'it'\\''s a file'");
    }

    #[test]
    fn shell_single_quote_with_metachars() {
        // Spaces, semicolons, dollar, backtick — all safe inside single quotes.
        assert_eq!(
            shell_single_quote("foo; rm -rf / $HOME `whoami`"),
            "'foo; rm -rf / $HOME `whoami`'"
        );
    }

    #[test]
    fn shell_single_quote_empty() {
        assert_eq!(shell_single_quote(""), "''");
    }
}
