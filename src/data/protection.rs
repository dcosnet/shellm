//! GPG-based data protection for `~/.shellm/`.
//!
//! Mirrors the original secpanel `dppw.tcl` script: bundles the entire
//! `~/.shellm/` directory tree into a tar.gz, then encrypts it symmetrically
//! with GnuPG (`gpg -c`) using a user-supplied passphrase. The encrypted
//! blob is written to `~/.shellm/spdata.lck`.
//!
//! Unlike the original (which only verified the passphrase on decrypt and
//! didn't actually restore the files), this implementation does a full
//! round-trip: encrypt on exit, decrypt on next startup.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::data::paths;

/// Path to the encrypted lock file.
pub fn lock_file_path() -> PathBuf {
    paths::shellm_dir().join("spdata.lck")
}

/// Returns `true` if GPG is available on the system.
pub fn gpg_available() -> bool {
    paths::which("gpg").is_some()
}

/// Encrypt `~/.shellm/` into `spdata.lck` using the given passphrase.
///
/// Steps:
///   1. Build a list of all files under `~/.shellm/` (excluding
///      `spdata.lck` itself and any leftover `spdata.lck.tmp`).
///   2. Write the passphrase to a temp file with mode 0600.
///   3. `tar -c -z -f - -T <filelist> | gpg -q --batch --passphrase-file <pwfile> -c > spdata.lck`
///   4. Delete the temp passphrase file.
pub fn encrypt(passphrase: &str) -> Result<(), String> {
    if !gpg_available() {
        return Err("gpg binary not found on PATH".into());
    }

    let shellm_dir = paths::shellm_dir();
    let lock_file = lock_file_path();
    let tmp_lock = shellm_dir.join("spdata.lck.tmp");

    // 1. Build file list.
    let filelist = list_files_under(&shellm_dir, &[&lock_file, &tmp_lock])?;
    let filelist_path = shellm_dir.join(".tarfiles");
    std::fs::write(&filelist_path, filelist.join("\n"))
        .map_err(|e| format!("write filelist: {e}"))?;

    // 2. Write passphrase to a temp file with 0600 perms.
    let pwfile = shellm_dir.join(format!(".pw_{}", timestamp_nanos()));
    {
        let mut f = std::fs::File::create(&pwfile).map_err(|e| e.to_string())?;
        f.write_all(passphrase.as_bytes()).map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&pwfile, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }

    // 3. tar | gpg > spdata.lck.tmp
    let tar_out = Command::new("tar")
        .arg("-c")
        .arg("-z")
        .arg("-f")
        .arg("-")
        .arg("-T")
        .arg(&filelist_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn tar: {e}"))?;

    let tar_stdout = tar_out.stdout.ok_or("no tar stdout")?;

    let mut gpg = Command::new("gpg")
        .arg("--batch")
        .arg("--quiet")
        .arg("--no-tty")
        .arg("--passphrase-file")
        .arg(&pwfile)
        .arg("--symmetric")
        .arg("--cipher-algo")
        .arg("AES256")
        .stdin(Stdio::from(tar_stdout))
        .stdout(std::fs::File::create(&tmp_lock).map_err(|e| e.to_string())?)
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn gpg: {e}"))?;

    let status = gpg.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp_lock);
        let _ = std::fs::remove_file(&pwfile);
        let _ = std::fs::remove_file(&filelist_path);
        return Err(format!("gpg exited with status {status}"));
    }

    // 4. Clean up temp files.
    let _ = std::fs::remove_file(&pwfile);
    let _ = std::fs::remove_file(&filelist_path);

    // Atomically replace the lock file.
    std::fs::rename(&tmp_lock, &lock_file).map_err(|e| e.to_string())?;

    Ok(())
}

/// Decrypt `spdata.lck` and restore the contents into `~/.shellm/`.
///
/// Steps:
///   1. Write the passphrase to a temp file.
///   2. `gpg -q --batch --passphrase-file <pwfile> -d spdata.lck | tar -x -z -f -`
///   3. Delete the temp passphrase file.
pub fn decrypt(passphrase: &str) -> Result<(), String> {
    if !gpg_available() {
        return Err("gpg binary not found on PATH".into());
    }

    let lock_file = lock_file_path();
    if !lock_file.exists() {
        return Err("no spdata.lck present".into());
    }

    let shellm_dir = paths::shellm_dir();
    let pwfile = shellm_dir.join(format!(".pw_{}", timestamp_nanos()));
    {
        let mut f = std::fs::File::create(&pwfile).map_err(|e| e.to_string())?;
        f.write_all(passphrase.as_bytes()).map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&pwfile, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }

    let gpg_out = Command::new("gpg")
        .arg("--batch")
        .arg("--quiet")
        .arg("--no-tty")
        .arg("--passphrase-file")
        .arg(&pwfile)
        .arg("--decrypt")
        .arg(&lock_file)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn gpg: {e}"))?;

    let gpg_stdout = gpg_out.stdout.ok_or("no gpg stdout")?;

    let mut tar = Command::new("tar")
        .arg("-x")
        .arg("-z")
        .arg("-f")
        .arg("-")
        .arg("-C")
        .arg(&shellm_dir)
        .stdin(Stdio::from(gpg_stdout))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn tar: {e}"))?;

    let status = tar.wait().map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&pwfile);

    if !status.success() {
        return Err(format!("tar exited with status {status}"));
    }

    Ok(())
}

/// Recursively list every file under `dir`, excluding any whose path matches
/// one of `exclude`. Returns absolute paths.
fn list_files_under(dir: &Path, exclude: &[&Path]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    walk(dir, dir, exclude, &mut out)?;
    Ok(out)
}

fn walk(root: &Path, dir: &Path, exclude: &[&Path], out: &mut Vec<String>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    for ent in rd {
        let ent = ent.map_err(|e| e.to_string())?;
        let p = ent.path();
        if exclude.iter().any(|x| **x == p) {
            continue;
        }
        let ft = match ent.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if ft.is_dir() {
            // Skip the .runfiles directory — it's a runtime scratch area
            // that shouldn't be encrypted.
            if p.file_name().and_then(|n| n.to_str()) == Some(".runfiles") {
                continue;
            }
            walk(root, &p, exclude, out)?;
        } else if ft.is_file() {
            out.push(p.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

fn timestamp_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}
