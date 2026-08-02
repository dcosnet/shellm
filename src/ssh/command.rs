//! Build ssh command lines from a Profile + Configs, matching the original
//! secpanel's `connect` proc semantics (see the spec doc §6).

use std::path::Path;

use crate::data::{
    profile::{Forward, Profile},
    Configs, SshImpl,
};

/// One token in the assembled ssh command. We keep `String` rather than
/// `OsString` for simplicity — secpanel's command building is byte-for-byte
/// mirrored from the Tcl original, which used sh-style string concatenation
/// and then handed the result to a shell-script runner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshCommand {
    pub argv: Vec<String>,
}

impl SshCommand {
    /// Render as a single shell-quoted string suitable for a `#!/bin/sh`
    /// runner script.
    pub fn to_shell_line(&self) -> String {
        self.argv
            .iter()
            .map(|a| shell_quote(a))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Resolve `<TARGET-HOST>` / `<LOCAL-HOST>` placeholders in forward entries
/// against the profile's host and the local hostname, returning the SSH arg
/// string `inport:host:outport` for each forward. `kind` is "L" or "R".
fn resolve_forwards(
    forwards: &[Forward],
    kind: char,
    target_host: &str,
    local_host: &str,
) -> Vec<String> {
    let mut out = Vec::with_capacity(forwards.len());
    for f in forwards {
        let host = if f.host == "<TARGET-HOST>" {
            target_host.to_string()
        } else if f.host == "<LOCAL-HOST>" {
            local_host.to_string()
        } else {
            f.host.clone()
        };
        out.push(format!("-{} {}:{}:{}", kind, f.listen_port, host, f.target_port));
    }
    out
}

/// Build the ssh command for a profile. `local_host` is the local machine's
/// hostname (used to resolve `<LOCAL-HOST>` placeholders in remote forwards).
pub fn build_ssh_command(profile: &Profile, configs: &Configs, local_host: &str) -> SshCommand {
    let mut argv: Vec<String> = Vec::with_capacity(24);

    // ssh binary
    argv.push(configs.sshbin.clone());

    // User
    if !profile.user.is_empty() && !profile.askuserspec {
        argv.push("-l".into());
        argv.push(profile.user.clone());
    }

    // Agent forwarding: always emit one of -A / -a.
    if profile.noagentforward {
        argv.push("-a".into());
    } else {
        argv.push("-A".into());
    }

    // X11 forwarding (inverted: x11forward=true means NO X11 → -x).
    if profile.x11forward {
        argv.push("-x".into());
    } else if configs.sshver == SshImpl::OpenSsh {
        argv.push("-X".into());
    }

    // -N (no remote command) — only OpenSSH, only if no command/subsys.
    if profile.noexec
        && configs.sshver == SshImpl::OpenSsh
        && profile.command.is_empty()
        && profile.subsys.is_empty()
    {
        argv.push("-N".into());
    }

    // Strict hostkey
    if profile.stricthost {
        argv.push("-o".into());
        argv.push("StrictHostKeyChecking=yes".into());
    }

    // SSH protocol version
    argv.push(profile.sshverconnect.flag().into());

    // IP version
    argv.push(profile.ipverconnect.flag().into());

    // Port
    if profile.port != 22 && profile.port != 0 {
        argv.push("-p".into());
        argv.push(profile.port.to_string());
    }

    // Cipher
    if profile.algo.is_emittable() {
        argv.push("-c".into());
        argv.push(profile.algo.as_str().into());
    }

    // Identity file
    if !profile.identity.as_os_str().is_empty() {
        argv.push("-i".into());
        argv.push(profile.identity.to_string_lossy().into_owned());
    }

    // Alternate ssh config file
    if !profile.cfgfile.as_os_str().is_empty() {
        argv.push("-F".into());
        argv.push(profile.cfgfile.to_string_lossy().into_owned());
    }

    // No privileged source port
    if profile.nopriv {
        argv.push("-P".into());
    }

    // Verbose / Quiet / Fork / Gateway
    if profile.verbose {
        argv.push("-v".into());
    }
    if profile.quiet {
        argv.push("-q".into());
    }
    if profile.fork {
        argv.push("-f".into());
    }
    if profile.gateway {
        argv.push("-g".into());
    }

    // Compression
    if profile.compress {
        argv.push("-C".into());
        // CompressionLevel (note the slightly different syntax between
        // OpenSSH and other SSH implementations, preserved from the
        // original).
        if configs.sshver == SshImpl::OpenSsh {
            argv.push("-o".into());
            argv.push(format!("CompressionLevel {}", profile.compressval));
        } else {
            argv.push("-o".into());
            argv.push(format!("CompressionLevel={}", profile.compressval));
        }
    }

    // Local forwards (-L)
    for lf in resolve_forwards(&profile.lfs, 'L', &profile.host, local_host) {
        argv.push(lf);
    }

    // Remote forwards (-R)
    for rf in resolve_forwards(&profile.rfs, 'R', &profile.host, local_host) {
        argv.push(rf);
    }

    // Host
    argv.push(profile.host.clone());

    // Command (or subsystem). Subsystem takes priority per original.
    if !profile.subsys.is_empty() {
        argv.push("-s".into());
        argv.push(profile.subsys.clone());
    } else if !profile.command.is_empty() && !profile.noexec {
        argv.push(profile.command.clone());
    }

    SshCommand { argv }
}

/// Quote a single shell token. Empty string becomes ''. Tokens containing
/// shell metacharacters get wrapped in single quotes (with internal single
/// quotes escaped as `'\''`).
pub fn shell_quote(s: &str) -> String {
    if s.is_empty() {
        return "''".to_string();
    }
    if s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':' | '@' | ',' | '+' | '=')) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        if c == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

/// Build the shell-script body for a key-distribution session, mirroring
/// `distkey` in the original. `pubkey_path` is the local `.pub` file;
/// `targets` is a list of (profile_name, Profile) pairs to distribute to.
pub fn build_keydist_script(
    pubkey_path: &Path,
    targets: &[(String, Profile)],
    configs: &Configs,
) -> String {
    let mut out = String::new();
    out.push_str("#!/bin/sh\n");
    out.push_str("# shellm key-distribution script\n\n");

    for (name, p) in targets {
        use std::fmt::Write as _;
        let user = if p.askuserspec || p.user.is_empty() {
            "<ASKFORUSER>".to_string()
        } else {
            p.user.clone()
        };
        let _ = writeln!(
            out,
            "# Distributing to {} ({}) — {}@{}:{}",
            name, p.title, user, p.host, p.port
        );
        let _ = writeln!(
            out,
            "{} -p {} -l {} {} 'mkdir $HOME/.ssh 2>/dev/null; grep \"$(cat {})\" $HOME/.ssh/authorized_keys > /dev/null 2>&1'",
            configs.sshbin, p.port, user, p.host,
            shell_quote(&pubkey_path.to_string_lossy())
        );
        let _ = writeln!(out, "DISTRET=$?");
        let _ = writeln!(out, "if [ $DISTRET = 0 ]; then");
        let _ = writeln!(out, "    echo \"Your public key is already on the remote host\"");
        let _ = writeln!(out, "elif [ $DISTRET = 255 ]; then");
        let _ = writeln!(out, "    echo \"There was an error connecting to {}\"", p.host);
        let _ = writeln!(out, "else");
        let _ = writeln!(
            out,
            "    {} -p {} -l {} {} 'cat >> $HOME/.ssh/authorized_keys; chmod 600 $HOME/.ssh/authorized_keys; chmod 700 $HOME/.ssh' < {}",
            configs.sshbin, p.port, user, p.host,
            shell_quote(&pubkey_path.to_string_lossy())
        );
        let _ = writeln!(out, "fi");
        let _ = writeln!(out, "\necho ==============================================================\n");
    }

    out.push_str("\necho \"Key-Distribution finished\"");
    out.push_str("\necho \"Press <Return> to continue...\"");
    out.push_str("\nread end\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::profile::Profile;
    use std::path::PathBuf;

    #[test]
    fn basic_command() {
        let mut p = Profile::default();
        p.title = "T".into();
        p.host = "example.com".into();
        p.user = "root".into();
        p.port = 22;
        let c = Configs::default();
        let cmd = build_ssh_command(&p, &c, "myhost");
        assert_eq!(cmd.argv[0], "ssh");
        assert!(cmd.argv.contains(&"-l".to_string()));
        assert!(cmd.argv.contains(&"root".to_string()));
        // Compression default on → -C
        assert!(cmd.argv.contains(&"-C".to_string()));
        // Default sshver is V2 → -2
        assert!(cmd.argv.contains(&"-2".to_string()));
        // Default ipver is V4 → -4
        assert!(cmd.argv.contains(&"-4".to_string()));
        // Agent forwarding default → -A
        assert!(cmd.argv.contains(&"-A".to_string()));
        // X11 default (false + OpenSSH) → -X
        assert!(cmd.argv.contains(&"-X".to_string()));
        // Port 22 → no -p
        assert!(!cmd.argv.contains(&"-p".to_string()));
        // host at end
        assert_eq!(cmd.argv.last().unwrap(), "example.com");
    }

    #[test]
    fn port_forward() {
        let mut p = Profile::default();
        p.host = "ex.com".into();
        p.lfs.push(Forward::new(8080, "<TARGET-HOST>", 80));
        let c = Configs::default();
        let cmd = build_ssh_command(&p, &c, "myhost");
        assert!(cmd.argv.iter().any(|a| a == "-L 8080:ex.com:80"));
    }

    #[test]
    fn shell_quote_basic() {
        assert_eq!(shell_quote("hello"), "hello");
        assert_eq!(shell_quote(""), "''");
        assert_eq!(shell_quote("a b"), "'a b'");
        assert_eq!(shell_quote("a'b"), "'a'\\''b'");
    }

    #[test]
    fn custom_identity_and_cfgfile() {
        let mut p = Profile::default();
        p.host = "ex.com".into();
        p.identity = PathBuf::from("/home/foo/.ssh/id_rsa");
        p.cfgfile = PathBuf::from("/home/foo/.ssh/alt_config");
        p.algo = crate::data::profile::Algo::Blowfish;
        p.port = 2222;
        let c = Configs::default();
        let cmd = build_ssh_command(&p, &c, "myhost");
        let line = cmd.to_shell_line();
        assert!(line.contains("-i /home/foo/.ssh/id_rsa"));
        assert!(line.contains("-F /home/foo/.ssh/alt_config"));
        assert!(line.contains("-c blowfish"));
        assert!(line.contains("-p 2222"));
    }
}
