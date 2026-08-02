//! ssh-keygen operations.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::data::{KeyType, Configs};

/// Result of an ssh-keygen info lookup.
#[derive(Debug, Clone)]
pub struct KeyInfo {
    /// `ssh-keygen -l -f <key>` output (fingerprint line).
    pub fingerprint: String,
    /// `ssh-keygen -B -f <key>` output (bubblebabble line).
    pub bubblebabble: String,
}

/// Look up fingerprint + bubblebabble for a key file.
pub fn key_info(key_path: &Path) -> std::io::Result<KeyInfo> {
    let fp_out = Command::new("ssh-keygen").arg("-l").arg("-f").arg(key_path).output()?;
    let bb_out = Command::new("ssh-keygen").arg("-B").arg("-f").arg(key_path).output()?;
    Ok(KeyInfo {
        fingerprint: String::from_utf8_lossy(&fp_out.stdout).trim().to_string(),
        bubblebabble: String::from_utf8_lossy(&bb_out.stdout).trim().to_string(),
    })
}

/// Generate a new keypair. `passphrase` may be empty to indicate no passphrase.
pub fn generate_keypair(
    configs: &Configs,
    key_type: KeyType,
    key_path: &Path,
    passphrase: &str,
    comment: &str,
) -> std::io::Result<()> {
    let mut cmd = Command::new(&configs.keygenbin);
    cmd.arg("-t").arg(key_type.ssh_keygen_arg());
    cmd.arg("-f").arg(key_path);
    if passphrase.is_empty() {
        cmd.arg("-N").arg("");
    } else {
        cmd.arg("-N").arg(passphrase);
    }
    if !comment.is_empty() {
        cmd.arg("-C").arg(comment);
    }
    let out = cmd.output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(std::io::Error::new(std::io::ErrorKind::Other, err.to_string()));
    }
    Ok(())
}

/// Change passphrase on a key (`ssh-keygen -p -f <key> -P <old> -N <new>`).
pub fn change_passphrase(
    configs: &Configs,
    key_path: &Path,
    old_pass: &str,
    new_pass: &str,
) -> std::io::Result<()> {
    let mut cmd = Command::new(&configs.keygenbin);
    cmd.arg("-p");
    cmd.arg("-f").arg(key_path);
    cmd.arg("-P").arg(old_pass);
    cmd.arg("-N").arg(new_pass);
    let out = cmd.output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(std::io::Error::new(std::io::ErrorKind::Other, err.to_string()));
    }
    Ok(())
}

/// Delete a keypair (both the private and public file).
pub fn delete_keypair(name: &str) -> std::io::Result<()> {
    let ssh = crate::data::paths::ssh_dir();
    let priv_p = ssh.join(name);
    let pub_p = ssh.join(format!("{name}.pub"));
    if priv_p.exists() {
        std::fs::remove_file(priv_p)?;
    }
    if pub_p.exists() {
        std::fs::remove_file(pub_p)?;
    }
    Ok(())
}

/// List all `~/.ssh/*.pub` files (returns the basename without `.pub`).
pub fn list_public_keys() -> Vec<String> {
    let ssh = crate::data::paths::ssh_dir();
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&ssh) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("pub") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    out.push(stem.to_string());
                }
            }
        }
    }
    out.sort();
    out
}

/// Look up info on a host-key line from `~/.ssh/known_hosts`.
pub fn hostkey_info(configs: &Configs, hostname: &str) -> std::io::Result<KeyInfo> {
    // ssh-keygen -F <host> -l will print the fingerprint if the host is found.
    let mut cmd = Command::new(&configs.keygenbin);
    cmd.arg("-F").arg(hostname).arg("-l");
    let out = cmd.output()?;
    let fp = String::from_utf8_lossy(&out.stdout).trim().to_string();

    let mut cmd2 = Command::new(&configs.keygenbin);
    cmd2.arg("-F").arg(hostname).arg("-B");
    let out2 = cmd2.output()?;
    let bb = String::from_utf8_lossy(&out2.stdout).trim().to_string();

    Ok(KeyInfo {
        fingerprint: fp,
        bubblebabble: bb,
    })
}

/// Remove a host from `~/.ssh/known_hosts` (`ssh-keygen -R <host>`).
pub fn remove_hostkey(configs: &Configs, hostname: &str) -> std::io::Result<()> {
    let out = Command::new(&configs.keygenbin)
        .arg("-R")
        .arg(hostname)
        .output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(std::io::Error::new(std::io::ErrorKind::Other, err.to_string()));
    }
    Ok(())
}

/// Parse `~/.ssh/known_hosts` and return a list of (hostname, keytype, key)
/// tuples. Handles both plain (`host keytype key`) and hashed
/// (`|1|hash|hash keytype key`) entries — for hashed entries the hostname is
/// returned as `|1|...` (truncated).
pub fn read_known_hosts() -> Vec<(String, String)> {
    let path = crate::data::paths::known_hosts_file();
    let s = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Format: hostnames keytype key [comment]
        // hostnames may be comma-separated, or hashed (starting with |1|).
        let mut it = line.splitn(3, char::is_whitespace);
        let host = it.next().unwrap_or("").to_string();
        let keytype = it.next().unwrap_or("").to_string();
        out.push((host, keytype));
    }
    out
}

/// Default path for a new key of `key_type` (e.g. `~/.ssh/id_rsa`).
pub fn default_key_path(key_type: KeyType) -> PathBuf {
    crate::data::paths::ssh_dir().join(key_type.default_filename())
}
