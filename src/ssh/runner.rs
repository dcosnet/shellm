//! Runner-script mechanism — mirrors the original `provrunfile` proc.
//!
//! The original secpanel wrote two files in `~/.secpanel/.runfiles/` (heritage
//! mention; shellm uses `~/.shellm/.runfiles/`):
//!   1. `runproc.<ts>` — the inner script: `#!/bin/sh\n<cmd>\n[rm -f $cf]`
//!   2. `runproc.<ts>-run` — the outer wrapper: `exec <terminal> ... <inner>`
//!
//! The outer was exec'd (with `&` for background mode). The inner self-deleted
//! in `nobg` mode (used by key-gen and other interactive prompts).
//!
//! We preserve this pattern because it gives us:
//!   * An audit trail of every command shellm has launched (the trace.log
//!     entry plus the actual script file when `bg`).
//!   * A clean way to hand the command to a terminal emulator (we can't just
//!     `Command::new("xterm").arg("-e").arg(ssh).arg(...)` because the command
//!     is built up as a single shell string with shell-quoted args).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::data::{Configs, TerminalSpec};
use crate::ssh::command::SshCommand;

/// Result of launching a terminal session.
#[derive(Debug, Clone)]
pub struct Launched {
    /// Path to the inner runner script (`runproc.<ts>`).
    pub inner_script: PathBuf,
    /// Path to the outer wrapper script (`runproc.<ts>-run`). `None` when
    /// we launched without a terminal (direct exec, e.g. SFTP).
    pub outer_script: Option<PathBuf>,
    /// The PID of the spawned process (the terminal), if any.
    pub pid: Option<u32>,
}

/// Mode controlling whether the terminal should stay open after the command
/// exits (matching the original's `nobg` vs `bg` distinction).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgMode {
    /// The terminal stays open; the inner script self-deletes after running.
    /// Used for key-generation and other operations where the user needs to
    /// see output before the terminal closes.
    NoBg,
    /// The terminal is launched in the background (returns immediately).
    /// Used for SSH connections.
    Bg,
}

/// Mode controlling whether to launch a terminal at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermMode {
    /// Launch inside the configured terminal emulator.
    Term,
    /// Launch directly, no terminal (used for SFTP/file managers).
    NoTerm,
}

/// Builder for a single launch.
pub struct LaunchSpec<'a> {
    pub configs: &'a Configs,
    pub term_spec: &'a TerminalSpec,
    /// Window title (goes after the terminal's title flag).
    pub title: String,
    /// The actual ssh/sftp/keygen command to run.
    pub command: String,
    /// Terminal-mode (Term vs NoTerm).
    pub term_mode: TermMode,
    /// Background behaviour (Bg vs NoBg).
    pub bg: BgMode,
    /// If true, start the terminal iconified.
    pub iconified: bool,
    /// If true, wrap the runner in a `shellm.wait`-style snippet so the
    /// user must press Return after the command exits.
    pub wait_after: bool,
}

impl<'a> LaunchSpec<'a> {
    pub fn terminal(configs: &'a Configs, spec: &'a TerminalSpec, title: impl Into<String>, command: impl Into<String>) -> Self {
        Self {
            configs,
            term_spec: spec,
            title: title.into(),
            command: command.into(),
            term_mode: TermMode::Term,
            bg: BgMode::Bg,
            iconified: false,
            wait_after: false,
        }
    }
}

/// Write the runner scripts to `~/.shellm/.runfiles/` and spawn the outer
/// wrapper. Returns the paths and PID.
pub fn launch(spec: LaunchSpec<'_>) -> std::io::Result<Launched> {
    let runfiles = crate::data::paths::runfiles_dir();
    std::fs::create_dir_all(&runfiles)?;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    let inner_path = runfiles.join(format!("runproc.{ts}"));
    let outer_path = runfiles.join(format!("runproc.{ts}-run"));

    // --- inner script ---
    let mut inner = String::new();
    inner.push_str("#!/bin/sh\n");
    inner.push_str("# shellm runner script\n");
    inner.push_str(&spec.command);
    inner.push('\n');
    if spec.bg == BgMode::NoBg {
        // Self-delete on completion.
        inner.push_str("\necho \"shellm: Cleaning up handling data for this operation...\"\n");
        inner.push_str(&format!("rm -f {}\n", shell_quote(&inner_path.to_string_lossy())));
    }
    std::fs::write(&inner_path, &inner)?;
    make_executable(&inner_path)?;

    // --- outer wrapper (terminal launch) ---
    let outer = match spec.term_mode {
        TermMode::NoTerm => {
            // Just run `command` directly. No terminal wrapper needed.
            // We still write a runner script for auditability.
            let mut s = String::new();
            s.push_str("#!/bin/sh\n");
            s.push_str(&spec.command);
            s.push('\n');
            std::fs::write(&outer_path, &s)?;
            make_executable(&outer_path)?;
            s
        }
        TermMode::Term => {
            let s = build_terminal_wrapper(spec.term_spec, &spec.title, &inner_path, spec.iconified, spec.wait_after);
            std::fs::write(&outer_path, &s)?;
            make_executable(&outer_path)?;
            s
        }
    };
    let _ = outer; // outer string is just for audit

    // Spawn the outer wrapper.
    let mut cmd = std::process::Command::new(&outer_path);
    if spec.bg == BgMode::Bg {
        // Detach: std::process::Command already detaches by default on Unix
        // once spawned. We don't need an explicit "&" because Rust spawns
        // child processes asynchronously.
    }

    // We can't actually display a GUI terminal on this server, but we still
    // spawn the process so the audit trail is correct. On a real desktop the
    // user's terminal emulator will appear.
    let pid = match cmd.spawn() {
        Ok(child) => {
            let pid = child.id();
            // Don't wait — let it run in the background.
            std::mem::forget(child);
            Some(pid)
        }
        Err(e) => {
            log::warn!("Could not spawn runner {}: {e}", outer_path.display());
            // Even if spawn fails (e.g. no DISPLAY on this server), the
            // scripts are written and can be inspected / run manually.
            None
        }
    };

    // Append to the trace log.
    let _ = crate::data::history::append_trace(&spec.command);

    Ok(Launched {
        inner_script: inner_path,
        outer_script: Some(outer_path),
        pid,
    })
}

/// Build the terminal-emulator wrapper script (the "outer" runner).
///
/// The original Tcl template was:
/// ```text
/// exec <xtermbin> [<iconpar>] <titlepar> "SSH Connection - <title>" \
///     <execpar> [<quotepar>] [<waittag>] <woption> <CONNFILE> [<woption>] [<quotepar>]
/// ```
/// Where `<CONNFILE>` was replaced by `provrunfile` with the inner script
/// path. We reproduce this faithfully.
pub fn build_terminal_wrapper(
    spec: &TerminalSpec,
    title: &str,
    inner_script: &Path,
    iconified: bool,
    wait_after: bool,
) -> String {
    let mut s = String::new();
    s.push_str("#!/bin/sh\n");
    s.push_str("# shellm terminal wrapper\n");
    s.push_str("exec ");
    s.push_str(&spec.path);

    if iconified && !spec.iconpar.is_empty() {
        s.push(' ');
        s.push_str(&spec.iconpar);
    }

    if !spec.titlepar.is_empty() {
        s.push(' ');
        s.push_str(&spec.titlepar);
        s.push(' ');
        s.push_str(&shell_quote(title));
    }

    s.push(' ');
    s.push_str(&spec.execpar);

    // If `connwait`, we want the terminal to wrap the runner in a
    // shellm.wait-style snippet. We synthesize it inline rather than
    // shipping a separate file (the original secpanel used `secpanel.wait`).
    let connfile_arg = if wait_after {
        // Build an inline shell expression that runs the inner script and
        // then waits for Return. We pass it through `sh -c`.
        let inner_str = shell_quote(&inner_script.to_string_lossy());
        format!(
            "sh -c {}",
            shell_quote(&format!(
                "{}; echo; echo \"---------- shellm ----------\"; echo \"Connection closed\"; echo \"Press <Return> to continue...\"; read _end",
                inner_str
            ))
        )
    } else {
        shell_quote(&inner_script.to_string_lossy())
    };

    // The original used `quotepar` (a single quote char) to wrap the path
    // when connwait was set; we don't need that because we already shell-quote
    // above. But we still respect `quotepar` when set (e.g. GNOME-Terminal
    // uses `"`).
    if !spec.quotepar.is_empty() && spec.quotepar != "\"" {
        // quotepar is some other char — emit it raw around the connfile arg.
        // (None of the default terminals use this, but we preserve the
        // behaviour for fidelity.)
        s.push(' ');
        s.push_str(&spec.quotepar);
        s.push_str(&connfile_arg);
        s.push_str(&spec.quotepar);
    } else {
        s.push(' ');
        s.push_str(&connfile_arg);
    }

    s.push('\n');
    s
}

/// Mark a file executable (chmod 0700).
fn make_executable(p: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Single-argument shell-quote (re-exported from ssh::command for convenience).
pub fn shell_quote(s: &str) -> String {
    crate::ssh::command::shell_quote(s)
}

/// Convenience: build a single SFTP launch (no terminal).
pub fn launch_sftp(configs: &Configs, url: &str) -> std::io::Result<Launched> {
    let prefix = configs.sftpbin.launch_prefix();
    let command = format!("{prefix}{url}");
    let spec = configs.terminal_spec();
    let ls = LaunchSpec {
        configs,
        term_spec: &spec,
        title: format!("shellm sftp"),
        command,
        term_mode: TermMode::NoTerm,
        bg: BgMode::Bg,
        iconified: false,
        wait_after: false,
    };
    launch(ls)
}

/// Convenience: build an SSH terminal launch.
pub fn launch_ssh(
    configs: &Configs,
    title: &str,
    ssh_cmd: &SshCommand,
    iconified: bool,
    wait_after: bool,
) -> std::io::Result<Launched> {
    let spec = configs.terminal_spec();
    let command = ssh_cmd.to_shell_line();
    let ls = LaunchSpec {
        configs,
        term_spec: &spec,
        title: format!("SSH Connection - {title}"),
        command,
        term_mode: TermMode::Term,
        bg: BgMode::Bg,
        iconified,
        wait_after,
    };
    launch(ls)
}

/// Convenience: launch an interactive command (key-gen, key-dist, etc.) in a
/// terminal that waits for the user to press Return.
pub fn launch_interactive(
    configs: &Configs,
    title: &str,
    command: &str,
) -> std::io::Result<Launched> {
    let spec = configs.terminal_spec();
    let ls = LaunchSpec {
        configs,
        term_spec: &spec,
        title: title.to_string(),
        command: command.to_string(),
        term_mode: TermMode::Term,
        bg: BgMode::NoBg,
        iconified: false,
        wait_after: true,
    };
    launch(ls)
}

/// Best-effort cleanup of the runfiles directory (mirrors the original
/// secpanel `do_exit`'s `file delete -force` on each child of
/// `~/.shellm/.runfiles/`).
pub fn cleanup_runfiles() {
    let dir = crate::data::paths::runfiles_dir();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for ent in rd.flatten() {
            let _ = std::fs::remove_file(ent.path());
        }
    }
}
