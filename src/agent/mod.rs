//! SSH agent management — mirrors the `manage_agent` proc.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::data::Configs;

/// State of the SSH agent as shellm understands it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentState {
    /// No agent is running (or none that shellm knows about).
    None,
    /// shellm started this agent.
    Ours,
    /// An agent was already running when shellm started (env vars set).
    External,
}

impl AgentState {
    pub fn is_active(&self) -> bool {
        !matches!(self, AgentState::None)
    }

    pub fn label(&self) -> &'static str {
        match self {
            AgentState::None => "No Agent",
            AgentState::Ours => "Agent active",
            AgentState::External => "Agent active (external)",
        }
    }
}

/// Information about a running agent.
#[derive(Debug, Clone, Default)]
pub struct AgentInfo {
    pub auth_sock: Option<String>,
    pub agent_pid: Option<String>,
    pub identities: Vec<String>,
}

/// Detect an external agent from environment variables.
pub fn detect_external() -> Option<AgentInfo> {
    let sock = std::env::var("SSH_AUTH_SOCK").ok();
    let pid = std::env::var("SSH_AGENT_PID").ok();
    if sock.is_some() && pid.is_some() {
        let mut info = AgentInfo {
            auth_sock: sock,
            agent_pid: pid,
            identities: Vec::new(),
        };
        // `ssh-add -L` lists full public key blobs — the original took the
        // 3rd whitespace field (the comment). We do the same.
        if let Ok(out) = std::process::Command::new("ssh-add").arg("-L").output() {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout);
                for line in s.lines() {
                    let mut it = line.split_whitespace();
                    let _ = it.next();
                    let _ = it.next();
                    if let Some(comment) = it.next() {
                        info.identities.push(comment.to_string());
                    } else {
                        // No comment — use the whole blob.
                        info.identities.push(line.to_string());
                    }
                }
            }
        }
        Some(info)
    } else {
        None
    }
}

/// Launch `ssh-agent` and apply its env vars to our process. Returns the
/// parsed environment on success.
pub fn launch_agent(configs: &Configs) -> std::io::Result<AgentInfo> {
    // If there's already an agent, don't clobber it.
    if std::env::var("SSH_AUTH_SOCK").is_ok() && std::env::var("SSH_AGENT_PID").is_ok() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "An agent appears to be running already",
        ));
    }

    // Verify the agent binary exists.
    if !crate::data::paths::which(&configs.agentbin).map(|p| p.exists()).unwrap_or(false) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("ssh-agent binary not found: {}", configs.agentbin),
        ));
    }

    // ssh-agent -c prints csh-style `setenv SSH_AUTH_SOCK ...` lines.
    // We accept both csh (-c) and sh (default) styles for portability.
    let out = Command::new(&configs.agentbin).arg("-s").output()?;
    if !out.status.success() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("ssh-agent failed: {}", String::from_utf8_lossy(&out.stderr)),
        ));
    }
    let s = String::from_utf8_lossy(&out.stdout);

    let mut env: HashMap<String, String> = HashMap::new();
    for line in s.lines() {
        // sh-style:  SSH_AUTH_SOCK=/tmp/...; export SSH_AUTH_SOCK;
        // csh-style: setenv SSH_AUTH_SOCK /tmp/...;
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim().trim_start_matches("setenv ").trim().to_string();
            let rest = &line[eq + 1..];
            let val = rest.trim_end_matches(';').trim().trim_matches(';').trim().to_string();
            if key == "SSH_AUTH_SOCK" || key == "SSH_AGENT_PID" {
                env.insert(key, val);
            }
        } else if let Some(rest) = line.strip_prefix("setenv ") {
            let mut it = rest.split_whitespace();
            if let (Some(k), Some(v)) = (it.next(), it.next()) {
                if k == "SSH_AUTH_SOCK" || k == "SSH_AGENT_PID" {
                    env.insert(k.to_string(), v.trim_end_matches(';').to_string());
                }
            }
        }
    }

    let sock = env.get("SSH_AUTH_SOCK").cloned();
    let pid = env.get("SSH_AGENT_PID").cloned();
    if let (Some(s), Some(p)) = (sock.as_ref(), pid.as_ref()) {
        std::env::set_var("SSH_AUTH_SOCK", s);
        std::env::set_var("SSH_AGENT_PID", p);
    } else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "ssh-agent output did not contain expected env vars",
        ));
    }

    Ok(AgentInfo {
        auth_sock: sock,
        agent_pid: pid,
        identities: Vec::new(),
    })
}

/// Kill the agent (only if we started it).
pub fn kill_agent(_configs: &Configs) -> std::io::Result<()> {
    let pid = std::env::var("SSH_AGENT_PID");
    if let Ok(pid) = pid {
        let _ = Command::new("ssh-agent").arg("-k").output();
        std::env::remove_var("SSH_AUTH_SOCK");
        std::env::remove_var("SSH_AGENT_PID");
        log::info!("Killed ssh-agent pid={pid}");
    }
    Ok(())
}

/// Run `ssh-add -l` and return its output (one identity per line).
pub fn list_identities() -> String {
    match Command::new("ssh-add").arg("-l").output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
        Err(_) => String::new(),
    }
}

/// Add an identity file to the agent. Sets `SSH_ASKPASS` if `configs.sshver`
/// is OpenSSH (mirrors the original).
pub fn add_identity(configs: &Configs, key_path: &Path) -> std::io::Result<()> {
    let mut cmd = Command::new(&configs.addbin);
    cmd.arg(key_path);
    cmd.stdin(std::process::Stdio::null());
    if configs.sshver == crate::data::SshImpl::OpenSsh {
        if let Some(p) = crate::data::paths::which(&configs.askpassbin) {
            cmd.env("SSH_ASKPASS", p);
        }
    }
    let out = cmd.output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        log::warn!("ssh-add failed: {err}");
        return Err(std::io::Error::new(std::io::ErrorKind::Other, err.to_string()));
    }
    Ok(())
}

/// Remove an identity from the agent (`ssh-add -d <file>`).
pub fn remove_identity(configs: &Configs, key_path: &Path) -> std::io::Result<()> {
    let out = Command::new(&configs.addbin)
        .arg("-d")
        .arg(key_path)
        .output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(std::io::Error::new(std::io::ErrorKind::Other, err.to_string()));
    }
    Ok(())
}

/// Default identity file — `~/.ssh/id_rsa` if it exists, else the first
/// standard name that does.
pub fn default_identity() -> Option<PathBuf> {
    let ssh = crate::data::paths::ssh_dir();
    for name in ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519", "identity"] {
        let p = ssh.join(name);
        if p.exists() {
            return Some(p);
        }
    }
    None
}
