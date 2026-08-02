//! Profile export — produces a self-contained shell script, an SSH config
//! file entry, or a desktop launcher (.desktop file) for a given profile.

use crate::data::{profile::Algo, Configs, Profile};
use crate::message::ExportFormat;
use crate::ssh::command::shell_quote;
use std::fmt::Write as _;

/// Produce the export text for `profile` in the given `format`.
pub fn export_profile(profile: &Profile, configs: &Configs, format: ExportFormat) -> String {
    match format {
        ExportFormat::ShellScript => export_shell_script(profile, configs),
        ExportFormat::SshConfig => export_ssh_config(profile),
        ExportFormat::GnomeIcon | ExportFormat::KdeIcon => export_desktop_file(profile, format),
    }
}

/// Build a `#!/bin/sh` wrapper script that invokes ssh with the profile's
/// options. Mirrors the original `export` proc with `form=="sh"`.
fn export_shell_script(profile: &Profile, configs: &Configs) -> String {
    let local_host = crate::state::hostname();
    let cmd = crate::ssh::build_ssh_command(profile, configs, &local_host);
    let mut out = String::new();
    let _ = writeln!(out, "#!/bin/sh");
    let _ = writeln!(out, "# shellm-generated shell wrapper for profile: {}", profile.title);
    let _ = writeln!(out, "# Run this script to connect to {}@{}:{}", profile.user, profile.host, profile.port);
    let _ = writeln!(out);
    let _ = writeln!(out, "exec {}", cmd.to_shell_line());
    out
}

/// Build an SSH config-file entry. SSH config doesn't support every option
/// shellm profiles do, so we map the most important ones.
fn export_ssh_config(profile: &Profile) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# shellm-generated SSH config entry for: {}", profile.title);
    // Use the profile title (sanitized) as the Host alias.
    let alias = sanitize_alias(&profile.title);
    let _ = writeln!(out, "Host {alias}");
    let _ = writeln!(out, "    HostName {}", profile.host);
    if !profile.user.is_empty() {
        let _ = writeln!(out, "    User {}", profile.user);
    }
    if profile.port != 22 {
        let _ = writeln!(out, "    Port {}", profile.port);
    }
    if !profile.identity.as_os_str().is_empty() {
        let _ = writeln!(out, "    IdentityFile {}", profile.identity.to_string_lossy());
    }
    if !profile.cfgfile.as_os_str().is_empty() {
        // ssh -F takes a config file; we can't put it inside the config file
        // itself, but we can note it as a comment.
        let _ = writeln!(out, "    # CustomConfigFile {}", profile.cfgfile.to_string_lossy());
    }
    let _ = writeln!(out, "    ForwardAgent {}", if profile.noagentforward { "no" } else { "yes" });
    let _ = writeln!(out, "    ForwardX11 {}", if profile.x11forward { "no" } else { "yes" });
    if profile.compress {
        let _ = writeln!(out, "    Compression yes");
        let _ = writeln!(out, "    CompressionLevel {}", profile.compressval);
    }
    if profile.stricthost {
        let _ = writeln!(out, "    StrictHostKeyChecking yes");
    }
    if profile.gateway {
        let _ = writeln!(out, "    GatewayPorts yes");
    }
    if profile.algo != Algo::Default {
        let _ = writeln!(out, "    Cipher {}", profile.algo.as_str());
    }
    if !profile.command.is_empty() && !profile.noexec {
        let _ = writeln!(out, "    RemoteCommand {}", profile.command);
        let _ = writeln!(out, "    RequestTTY yes");
    }
    if profile.noexec {
        let _ = writeln!(out, "    RequestTTY no");
    }
    // Local forwards.
    for lf in &profile.lfs {
        let host = if lf.host == "<TARGET-HOST>" {
            profile.host.clone()
        } else {
            lf.host.clone()
        };
        let _ = writeln!(out, "    LocalForward {} {}:{}", lf.listen_port, host, lf.target_port);
    }
    // Remote forwards.
    let local_host = crate::state::hostname();
    for rf in &profile.rfs {
        let host = if rf.host == "<LOCAL-HOST>" {
            local_host.clone()
        } else {
            rf.host.clone()
        };
        let _ = writeln!(out, "    RemoteForward {} {}:{}", rf.listen_port, host, rf.target_port);
    }
    out
}

/// Build a `.desktop` launcher file.
fn export_desktop_file(profile: &Profile, format: ExportFormat) -> String {
    let local_host = crate::state::hostname();
    // For the .desktop file we synthesize a one-line ssh command. We can't
    // easily run a runner-script here, so we build the ssh command directly.
    let configs = Configs::default();
    let cmd = crate::ssh::build_ssh_command(profile, &configs, &local_host);
    let ssh_line = cmd.to_shell_line();

    let mut out = String::new();
    let _ = writeln!(out, "[Desktop Entry]");
    let _ = writeln!(out, "Version=1.0");
    let _ = writeln!(out, "Type=Application");
    let _ = writeln!(out, "Name=SSH: {}", profile.title);
    let _ = writeln!(out, "Comment=Connect to {}@{}:{}", profile.user, profile.host, profile.port);
    let _ = writeln!(out, "Icon=utilities-terminal");
    let _ = writeln!(out, "Exec=sh -c {}", shell_quote(&ssh_line));
    let _ = writeln!(out, "Terminal=true");
    let _ = writeln!(out, "Categories=Network;RemoteAccess;");
    if matches!(format, ExportFormat::KdeIcon) {
        let _ = writeln!(out, "X-KDE-SubstituteUID=false");
    }
    out
}

fn sanitize_alias(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Profile;

    #[test]
    fn shell_script_includes_ssh_command() {
        let mut p = Profile::default();
        p.title = "Test".into();
        p.host = "example.com".into();
        p.user = "root".into();
        let c = Configs::default();
        let out = export_shell_script(&p, &c);
        assert!(out.starts_with("#!/bin/sh"));
        assert!(out.contains("exec ssh"));
        assert!(out.contains("example.com"));
    }

    #[test]
    fn ssh_config_includes_host_alias() {
        let mut p = Profile::default();
        p.title = "My Server".into();
        p.host = "example.com".into();
        p.user = "root".into();
        p.port = 2222;
        let out = export_ssh_config(&p);
        assert!(out.contains("Host My_Server"));
        assert!(out.contains("HostName example.com"));
        assert!(out.contains("Port 2222"));
    }
}
