//! Terminal definitions — extends the original `termdefs.txt` set with
//! modern terminals (rs-mrxvt, rxvt-unicode, alacritty, kitty, wezterm, foot,
//! kgx, tabby, ghostty, warp).
//!
//! The default terminal is auto-detected at first run with this fallback
//! chain (matching the user's request):
//!   1. `rs-mrxvt`     (the user's rewrite of mrxvt — preferred default)
//!   2. `rxvt-unicode` (urxvt — common on legacy X11 setups)
//!   3. `alacritty`    (modern GPU-accelerated terminal)
//!   4. `xterm`        (always-available fallback)
//!
//! Users can override the choice in the Configs tab.

use serde::{Deserialize, Serialize};

/// All terminals supported by shellm. Includes the original 11 from
/// `termdefs.txt` plus modern additions (Tabby, Ghostty, Warp, etc.).
#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default,
)]
#[serde(rename_all = "PascalCase")]
pub enum TerminalKind {
    // --- Original termdefs.txt set (preserved for fidelity) ---
    Aterm,
    Eterm,
    MultiAterm,
    KdeTerminal,
    GnomeTerminal,
    #[default]
    Xterm,
    Rxvt,
    Mrxvt,
    Xvt,
    XfceTerminal,
    PuttysTerminal,

    // --- Modern additions ---
    /// rs-mrxvt — the user's Rust rewrite of mrxvt. Preferred default.
    RsMrxvt,
    /// rxvt-unicode (urxvt) — the de-facto X11 terminal on most Linux distros.
    RxvtUnicode,
    /// Alacritty — modern, GPU-accelerated, cross-platform.
    Alacritty,
    /// Kitty — GPU-accelerated, scriptable.
    Kitty,
    /// WezTerm — cross-platform, GPU-accelerated, Lua-configurable.
    WezTerm,
    /// Foot — Wayland-native lightweight terminal.
    Foot,
    /// GNOME Console (kgx) — modern GNOME terminal.
    GnomeConsole,
    /// xfce4-terminal (modern name; the original XFCE-Terminal used `Terminal`).
    Xfce4Terminal,
    /// Tabby — Electron-based, cross-platform, plugin ecosystem.
    Tabby,
    /// Ghostty — Mitchell Hashimoto's GPU-accelerated terminal (MIT).
    Ghostty,
    /// Warp — AI-first, Rust-based terminal (Apache 2.0).
    Warp,
}

impl TerminalKind {
    pub fn all() -> &'static [TerminalKind] {
        &[
            // Preferred default first, then modern alternatives
            TerminalKind::RsMrxvt,
            TerminalKind::Alacritty,
            TerminalKind::Kitty,
            TerminalKind::WezTerm,
            TerminalKind::Ghostty,
            TerminalKind::Warp,
            TerminalKind::Tabby,
            TerminalKind::Foot,
            TerminalKind::GnomeConsole,
            TerminalKind::RxvtUnicode,
            TerminalKind::Xfce4Terminal,
            // Original set (kept for backwards compatibility)
            TerminalKind::Mrxvt,
            TerminalKind::Xterm,
            TerminalKind::Rxvt,
            TerminalKind::Xvt,
            TerminalKind::Aterm,
            TerminalKind::Eterm,
            TerminalKind::MultiAterm,
            TerminalKind::KdeTerminal,
            TerminalKind::GnomeTerminal,
            TerminalKind::XfceTerminal,
            TerminalKind::PuttysTerminal,
        ]
    }

    /// Display label for the menu.
    pub fn label(&self) -> &'static str {
        match self {
            TerminalKind::Aterm => "Aterm",
            TerminalKind::Eterm => "Eterm",
            TerminalKind::MultiAterm => "Multi-Aterm",
            TerminalKind::KdeTerminal => "KDE Konsole",
            TerminalKind::GnomeTerminal => "GNOME Terminal (legacy)",
            TerminalKind::Xterm => "xterm",
            TerminalKind::Rxvt => "rxvt",
            TerminalKind::Mrxvt => "mrxvt (original)",
            TerminalKind::Xvt => "xvt",
            TerminalKind::XfceTerminal => "XFCE Terminal (legacy)",
            TerminalKind::PuttysTerminal => "PuTTY pterm",
            TerminalKind::RsMrxvt => "rs-mrxvt",
            TerminalKind::RxvtUnicode => "rxvt-unicode (urxvt)",
            TerminalKind::Alacritty => "Alacritty",
            TerminalKind::Kitty => "Kitty",
            TerminalKind::WezTerm => "WezTerm",
            TerminalKind::Foot => "Foot",
            TerminalKind::GnomeConsole => "GNOME Console (kgx)",
            TerminalKind::Xfce4Terminal => "xfce4-terminal",
            TerminalKind::Tabby => "Tabby",
            TerminalKind::Ghostty => "Ghostty",
            TerminalKind::Warp => "Warp",
        }
    }

    /// Returns `true` if this terminal is modern (added in the Rust port).
    pub fn is_modern(&self) -> bool {
        matches!(
            self,
            TerminalKind::RsMrxvt
                | TerminalKind::RxvtUnicode
                | TerminalKind::Alacritty
                | TerminalKind::Kitty
                | TerminalKind::WezTerm
                | TerminalKind::Foot
                | TerminalKind::GnomeConsole
                | TerminalKind::Xfce4Terminal
                | TerminalKind::Tabby
                | TerminalKind::Ghostty
                | TerminalKind::Warp
        )
    }

    pub fn from_legacy_str(s: &str) -> Option<Self> {
        for k in Self::all() {
            if k.label() == s {
                return Some(*k);
            }
        }
        // Map a few common aliases.
        match s {
            "Xterm" => Some(TerminalKind::Xterm),
            "MRXVT" => Some(TerminalKind::Mrxvt),
            "mrxvt" => Some(TerminalKind::Mrxvt),
            "rs-mrxvt" => Some(TerminalKind::RsMrxvt),
            "RXVT" => Some(TerminalKind::Rxvt),
            _ => None,
        }
    }

    /// Auto-detect the best available terminal. Tries the user's preferred
    /// fallback chain (rs-mrxvt → rxvt-unicode → alacritty → xterm) and
    /// returns the first one whose binary is on `PATH`.
    pub fn detect_default() -> TerminalKind {
        for candidate in [
            TerminalKind::RsMrxvt,
            TerminalKind::RxvtUnicode,
            TerminalKind::Alacritty,
            TerminalKind::Kitty,
            TerminalKind::WezTerm,
            TerminalKind::Ghostty,
            TerminalKind::Warp,
            TerminalKind::Tabby,
            TerminalKind::Foot,
            TerminalKind::GnomeConsole,
            TerminalKind::Xfce4Terminal,
            TerminalKind::Mrxvt,
            TerminalKind::KdeTerminal,
            TerminalKind::GnomeTerminal,
            TerminalKind::Xterm,
        ] {
            let spec = candidate.spec();
            if crate::data::paths::which(&spec.path).is_some() {
                return candidate;
            }
        }
        // Ultimate fallback — even if nothing is installed, return rs-mrxvt
        // as the configured default (the user said to assume it's there).
        TerminalKind::RsMrxvt
    }

    /// Returns `true` if the terminal's binary is available on `PATH`.
    pub fn is_available(&self) -> bool {
        crate::data::paths::which(&self.spec().path).is_some()
    }
}

impl std::fmt::Display for TerminalKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

impl TerminalKind {
    /// Returns the per-terminal command-line spec.
    pub fn spec(&self) -> TerminalSpec {
        match self {
            // ===== Modern terminals =====
            //
            // rs-mrxvt is a Rust rewrite of mrxvt. As of this writing it
            // doesn't yet implement the `-title` / `-iconic` flags (clap
            // rejects them as unknown arguments), so we leave `titlepar`
            // and `iconpar` empty — `build_terminal_wrapper` skips them
            // when empty, and rs-mrxvt gets just `rs-mrxvt -e <runner>`.
            //
            // When rs-mrxvt adds title support (presumably as `--title` or
            // `-T` or whatever the maintainer prefers), update this spec
            // and the flags will start being passed automatically.
            TerminalKind::RsMrxvt => TerminalSpec {
                path: "rs-mrxvt".into(),
                titlepar: String::new(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
            TerminalKind::RxvtUnicode => TerminalSpec {
                path: "urxvt".into(),
                titlepar: "-title".into(),
                quotepar: String::new(),
                iconpar: "-iconic".into(),
                execpar: "-e".into(),
            },
            TerminalKind::Alacritty => TerminalSpec {
                path: "alacritty".into(),
                // Alacritty uses `--title` (long flag) and `--command` (or `-e`).
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
            TerminalKind::Kitty => TerminalSpec {
                path: "kitty".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
            TerminalKind::WezTerm => TerminalSpec {
                path: "wezterm".into(),
                titlepar: "--config".into(), // wezterm start --title doesn't exist; we use a workaround
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
                // Note: wezterm's actual CLI is `wezterm start -- TITLE cmd...`,
                // but for our purposes (build_terminal_wrapper) the simpler
                // form `wezterm -e CMD` works because wezterm accepts that too.
            },
            TerminalKind::Foot => TerminalSpec {
                path: "foot".into(),
                titlepar: "-T".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
            TerminalKind::GnomeConsole => TerminalSpec {
                path: "kgx".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
                // Note: kgx's `-e` is deprecated but still works.
            },
            TerminalKind::Xfce4Terminal => TerminalSpec {
                path: "xfce4-terminal".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-x".into(),
            },
            TerminalKind::Tabby => TerminalSpec {
                // Tabby (formerly Terminus) is Electron-based and its CLI
                // doesn't have a classic xterm-style `-e` flag. The most
                // reliable way to run a command in a new Tabby window is
                // `tabby -- <cmd>...`, where `--` is the POSIX separator
                // that Tabby's Commander.js CLI respects. Tabby will spawn
                // the command in its default profile's shell.
                //
                // Tabby does not expose a CLI flag to set the window title
                // (the title comes from the active Tabby profile), so
                // `titlepar` and `iconpar` are left empty.
                path: "tabby".into(),
                titlepar: String::new(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "--".into(),
            },
            TerminalKind::Ghostty => TerminalSpec {
                // Ghostty (Mitchell Hashimoto's terminal, MIT, open-sourced
                // late 2024) supports the classic xterm-style `-e` flag and
                // `--title=VALUE` for the window title. We use the
                // space-separated form `--title VALUE` which Ghostty also
                // accepts.
                path: "ghostty".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
            TerminalKind::Warp => TerminalSpec {
                // Warp (AI-first, Rust-based, Apache 2.0 as of early 2025)
                // installs as `warp-terminal` on Linux. Its CLI accepts
                // `--title VALUE` and `-e CMD` (xterm-compatible).
                path: "warp-terminal".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },

            // ===== Original termdefs.txt set (preserved verbatim) =====
            TerminalKind::Aterm => TerminalSpec {
                path: "aterm".into(),
                titlepar: "-title".into(),
                quotepar: String::new(),
                iconpar: "-iconic".into(),
                execpar: "-e".into(),
            },
            TerminalKind::Eterm => TerminalSpec {
                path: "Eterm".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: "--iconic".into(),
                execpar: "--exec".into(),
            },
            TerminalKind::MultiAterm => TerminalSpec {
                path: "multi-aterm".into(),
                titlepar: "-name".into(),
                quotepar: String::new(),
                iconpar: "-iconic".into(),
                execpar: "-exec".into(),
            },
            TerminalKind::KdeTerminal => TerminalSpec {
                path: "konsole".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
            TerminalKind::GnomeTerminal => TerminalSpec {
                path: "gnome-terminal".into(),
                titlepar: "-t".into(),
                quotepar: "\"".into(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
            TerminalKind::Xterm => TerminalSpec {
                path: "xterm".into(),
                titlepar: "-T".into(),
                quotepar: String::new(),
                iconpar: "-iconic".into(),
                execpar: "-e".into(),
            },
            TerminalKind::Rxvt => TerminalSpec {
                path: "rxvt".into(),
                titlepar: "-title".into(),
                quotepar: String::new(),
                iconpar: "-iconic".into(),
                execpar: "-e".into(),
            },
            TerminalKind::Mrxvt => TerminalSpec {
                path: "mrxvt".into(),
                titlepar: "-title".into(),
                quotepar: String::new(),
                iconpar: "-iconic".into(),
                execpar: "-e".into(),
            },
            TerminalKind::Xvt => TerminalSpec {
                path: "xvt".into(),
                titlepar: "-title".into(),
                quotepar: String::new(),
                iconpar: "-iconic".into(),
                execpar: "-e".into(),
            },
            TerminalKind::XfceTerminal => TerminalSpec {
                path: "Terminal".into(),
                titlepar: "--title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-x".into(),
            },
            TerminalKind::PuttysTerminal => TerminalSpec {
                path: "pterm".into(),
                titlepar: "-title".into(),
                quotepar: String::new(),
                iconpar: String::new(),
                execpar: "-e".into(),
            },
        }
    }
}

/// Per-terminal command-line shape. The original secpanel stored these in
/// `termdefs.txt` and sourced them into the `termtype()` array.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSpec {
    /// Binary name (looked up on `PATH`).
    pub path: String,
    /// Flag preceding the terminal window title.
    pub titlepar: String,
    /// A quote character (or empty) wrapping the runner file argument.
    pub quotepar: String,
    /// Flag (or empty) to start the terminal iconified.
    pub iconpar: String,
    /// Flag preceding the command to execute.
    pub execpar: String,
}
