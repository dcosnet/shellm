//! Global shellm configuration — `~/.shellm/config`.
//!
//! (The original Tcl/Tk secpanel used `~/.secpanel/config`.)

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::terminal::{TerminalKind, TerminalSpec};

/// SSH implementation in use. Affects a few flag choices (`-X` vs `-x`,
/// `-N`, `CompressionLevel` quoting).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SshImpl {
    #[default]
    OpenSsh,
    Other,
}

/// Which backend the SCP browser uses for remote file operations
/// (list / mkdir / delete). File transfers always use `scp`.
///
/// - `Scp` (default): runs `ssh host -- ls -la`, `ssh host -- mkdir -p`,
///   `ssh host -- rm -rf` for remote ops. No `sftp` binary required.
///   Modern `scp` (OpenSSH 9.0+) already uses the SFTP protocol under the
///   hood for transfers, so this is effectively "SFTP under the hood"
///   without the separate binary dependency.
/// - `Sftp` (opt-in): uses `sftp -b -` with batch scripts. Required on
///   restricted sshd configs where shell access is disabled but the sftp
///   subsystem is allowed (e.g. `Match User ... ForceCommand internal-sftp`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ScpBackend {
    #[default]
    Scp,
    Sftp,
}

impl ScpBackend {
    pub fn label(&self) -> &'static str {
        match self {
            ScpBackend::Scp => "scp + ssh (default; no sftp binary needed)",
            ScpBackend::Sftp => "sftp -b - (opt-in; for restricted sshd configs)",
        }
    }

    pub fn from_legacy(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "sftp" => ScpBackend::Sftp,
            _ => ScpBackend::Scp,
        }
    }
}

impl std::fmt::Display for ScpBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// SFTP client tag — what `sftp://` URLs are handed off to.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum SftpClient {
    Filezilla,
    GnomeNautilus,
    KdeKonqueror,
    #[default]
    None,
}

impl SftpClient {
    pub fn all() -> &'static [SftpClient] {
        &[
            SftpClient::Filezilla,
            SftpClient::GnomeNautilus,
            SftpClient::KdeKonqueror,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            SftpClient::Filezilla => "Filezilla",
            SftpClient::GnomeNautilus => "GNOME-Nautilus",
            SftpClient::KdeKonqueror => "KDE-Konqueror",
            SftpClient::None => "(none)",
        }
    }

    /// Returns the binary name to look up on PATH.
    pub fn binary(&self) -> &'static str {
        match self {
            SftpClient::Filezilla => "filezilla",
            SftpClient::GnomeNautilus => "nautilus",
            SftpClient::KdeKonqueror => "konqueror",
            SftpClient::None => "",
        }
    }

    /// Returns the launch prefix for an `sftp://...` URL.
    pub fn launch_prefix(&self) -> &'static str {
        match self {
            SftpClient::Filezilla => "filezilla -l interactive ",
            SftpClient::GnomeNautilus => "nautilus ",
            SftpClient::KdeKonqueror => "konqueror ",
            SftpClient::None => "",
        }
    }

    /// Parse from the legacy string form.
    pub fn from_legacy(s: &str) -> Self {
        match s {
            "Filezilla" => SftpClient::Filezilla,
            "GNOME-Nautilus" => SftpClient::GnomeNautilus,
            "KDE-Konqueror" => SftpClient::KdeKonqueror,
            _ => SftpClient::None,
        }
    }
}

impl std::fmt::Display for SftpClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// Color value (RGB). Stored as `#rrggbb`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ColorHex(pub String);

impl ColorHex {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The persistent global configuration, persisted to `~/.shellm/config`.
///
/// In the original secpanel this was a Tcl-sourceable file with
/// `set configs(key) value` lines. We persist as TOML but auto-import the
/// legacy format on first load.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Configs {
    // External binaries
    pub sshbin: String,
    pub keygenbin: String,
    pub agentbin: String,
    pub addbin: String,
    pub askpassbin: String,
    pub scpbin: String,
    pub sftpbin: SftpClient,
    /// Which backend the SCP browser uses for remote file ops. File
    /// transfers always use `scp`. See `ScpBackend` for details.
    pub scp_backend: ScpBackend,
    pub termver: TerminalKind,
    pub browserbin: String,
    pub sshver: SshImpl,

    // Data protection
    pub protectdata: bool,

    // Colors (None = use system default)
    pub fore: Option<String>,
    pub back: Option<String>,
    pub entfore: Option<String>,
    pub entback: String,
    pub listfore: Option<String>,
    pub listback: String,

    // Fonts
    pub fontfam: Option<String>,
    pub fontsize: Option<u32>,
    pub fontbold: bool,
    pub fontitalic: bool,
    pub sysfonts: bool,

    // Window behaviour
    pub wingeom: bool,
    pub startsat: bool,

    // Agent
    pub launcher: bool,
    pub defident: Option<PathBuf>,
}

impl Default for Configs {
    fn default() -> Self {
        Self {
            sshbin: "ssh".to_string(),
            keygenbin: "ssh-keygen".to_string(),
            agentbin: "ssh-agent".to_string(),
            addbin: "ssh-add".to_string(),
            askpassbin: "ssh-askpass".to_string(),
            scpbin: "scp".to_string(),
            sftpbin: SftpClient::Filezilla,
            // Default to scp+ssh for remote file ops — no sftp binary needed.
            // Users with restricted sshd configs (ForceCommand internal-sftp)
            // can opt in to the sftp -b - backend in the Configs tab.
            scp_backend: ScpBackend::Scp,
            // Auto-detect the best terminal at first run.
            // The fallback chain is: mrxvt → rxvt-unicode → alacritty → xterm.
            termver: TerminalKind::detect_default(),
            browserbin: "firefox".to_string(),
            sshver: SshImpl::OpenSsh,
            protectdata: false,
            fore: None,
            back: None,
            entfore: None,
            entback: "#fefefe".to_string(),
            listfore: None,
            listback: "#ffffff".to_string(),
            fontfam: None,
            fontsize: None,
            fontbold: false,
            fontitalic: false,
            sysfonts: true,
            wingeom: false,
            startsat: false,
            launcher: false,
            defident: None,
        }
    }
}

impl Configs {
    /// Load from disk, falling back to defaults if missing.
    pub fn load() -> Configs {
        let path = crate::data::paths::config_file();
        if !path.exists() {
            return Configs::default();
        }
        let s = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("Could not read config {}: {e}", path.display());
                return Configs::default();
            }
        };

        // Try TOML first.
        if let Ok(c) = toml::from_str::<Configs>(&s) {
            return c;
        }
        // Fall back to legacy Tcl-style `set configs(key) value`.
        parse_legacy_config(&s)
    }

    /// Save to disk as TOML.
    pub fn save(&self) -> std::io::Result<()> {
        let path = crate::data::paths::config_file();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let s = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(&path, s)
    }

    /// Look up the terminal spec for the configured `termver`.
    pub fn terminal_spec(&self) -> TerminalSpec {
        self.termver.spec()
    }
}

/// Parse the legacy Tcl-style config format:
/// ```tcl
/// set configs(sshbin) "ssh"
/// set configs(entback) #fefefe
/// set launcher 0
/// set defident "/home/foo/.ssh/id_rsa"
/// ```
pub fn parse_legacy_config(src: &str) -> Configs {
    let mut c = Configs::default();

    for raw in src.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(rest) = line.strip_prefix("set ") else { continue };
        let rest = rest.trim_start();

        // Either `configs(KEY) VAL` or `barevar VAL`.
        let (key, val) = match split_once_ws(rest) {
            Some(x) => x,
            None => continue,
        };
        let v = unquote(val.trim());

        if let Some(inner) = key
            .strip_prefix("configs(")
            .and_then(|s| s.strip_suffix(')'))
        {
            apply_legacy_configs_field(&mut c, inner, &v);
        } else {
            match key {
                "launcher" => c.launcher = v == "1" || v == "true",
                "defident" => {
                    if v.is_empty() {
                        c.defident = None;
                    } else {
                        c.defident = Some(PathBuf::from(v));
                    }
                }
                _ => {}
            }
        }
    }
    c
}

fn apply_legacy_configs_field(c: &mut Configs, key: &str, val: &str) {
    match key {
        "sshbin" => c.sshbin = val.to_string(),
        "keygenbin" => c.keygenbin = val.to_string(),
        "agentbin" => c.agentbin = val.to_string(),
        "addbin" => c.addbin = val.to_string(),
        "askpassbin" => c.askpassbin = val.to_string(),
        "scpbin" => c.scpbin = val.to_string(),
        "sftpbin" => c.sftpbin = SftpClient::from_legacy(val),
        "scp_backend" => c.scp_backend = ScpBackend::from_legacy(val),
        "termver" => {
            if let Some(t) = TerminalKind::from_legacy_str(val) {
                c.termver = t;
            }
        }
        "browserbin" => c.browserbin = val.to_string(),
        "sshver" => {
            c.sshver = if val.eq_ignore_ascii_case("openssh") {
                SshImpl::OpenSsh
            } else {
                SshImpl::Other
            }
        }
        "protectdata" => c.protectdata = val == "1" || val == "true",
        "fore" => c.fore = val_to_opt_color(val),
        "back" => c.back = val_to_opt_color(val),
        "entfore" => c.entfore = val_to_opt_color(val),
        "entback" => c.entback = val.to_string(),
        "listfore" => c.listfore = val_to_opt_color(val),
        "listback" => c.listback = val.to_string(),
        "fontfam" => c.fontfam = if val.is_empty() { None } else { Some(val.to_string()) },
        "fontsize" => c.fontsize = val.parse().ok(),
        "fontbold" => c.fontbold = val == "1" || val == "true",
        "fontitalic" => c.fontitalic = val == "1" || val == "true",
        "sysfonts" => c.sysfonts = val == "1" || val == "true",
        "wingeom" => c.wingeom = val == "1" || val == "true",
        "startsat" => c.startsat = val == "1" || val == "true",
        // `xtermbin` is a runtime-only cache — ignore on load.
        _ => {}
    }
}

fn val_to_opt_color(v: &str) -> Option<String> {
    if v.is_empty() {
        None
    } else {
        Some(v.to_string())
    }
}

fn split_once_ws(s: &str) -> Option<(&str, &str)> {
    let mut it = s.splitn(2, |c: char| c.is_whitespace());
    let k = it.next()?.trim();
    let v = it.next()?.trim();
    if k.is_empty() {
        None
    } else {
        Some((k, v))
    }
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_config_parse() {
        let src = r#"
set configs(sshbin) "ssh"
set configs(entback) #fefefe
set configs(listback) #ffffff
set configs(termver) "Xterm"
set configs(sftpbin) "Filezilla"
set launcher 1
set defident "/home/foo/.ssh/id_rsa"
"#;
        let c = parse_legacy_config(src);
        assert_eq!(c.sshbin, "ssh");
        assert_eq!(c.entback, "#fefefe");
        assert_eq!(c.listback, "#ffffff");
        assert_eq!(c.termver, TerminalKind::Xterm);
        assert_eq!(c.sftpbin, SftpClient::Filezilla);
        assert!(c.launcher);
        assert_eq!(
            c.defident.as_deref(),
            Some(std::path::Path::new("/home/foo/.ssh/id_rsa"))
        );
    }

    #[test]
    fn round_trip_default_configs() {
        let c = Configs::default();
        let s = toml::to_string(&c).unwrap();
        let c2: Configs = toml::from_str(&s).unwrap();
        assert_eq!(c, c2);
    }
}
