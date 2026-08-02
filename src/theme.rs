//! Visual theme — Tk-like styling for the iced port.
//!
//! The original secpanel used a fairly standard Tk look:
//!   * Light grey (#e2e2de) scrollbar troughs
//!   * White listbox background (#ffffff)
//!   * Near-white entry background (#fefefe)
//!   * A green status indicator when the agent is active, red otherwise
//!   * Groove-border frames around groups of controls
//!
//! iced's default theme is "flat" modern — we override key colours to evoke
//! the original Tk aesthetic while still feeling native on modern desktops.

use iced::Color;

/// Convert a `#rrggbb` string to an iced `Color`.
pub fn hex(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return Color::BLACK;
    }
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
    Color::from_rgb8(r, g, b)
}

/// Convert an iced Color back to `#rrggbb`.
pub fn to_hex(c: Color) -> String {
    let r = (c.r * 255.0) as u8;
    let g = (c.g * 255.0) as u8;
    let b = (c.b * 255.0) as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Palette used throughout shellm.
pub struct Palette {
    /// Window background (light grey, like Tk's default).
    pub bg: Color,
    /// Window foreground (text).
    pub fg: Color,
    /// Entry widget background.
    pub ent_back: Color,
    /// Entry widget foreground.
    pub ent_fore: Color,
    /// Listbox background.
    pub list_back: Color,
    /// Listbox foreground.
    pub list_fore: Color,
    /// Trough / scrollbar background (the #e2e2de from the original).
    pub trough: Color,
    /// Active agent indicator (green).
    pub agent_active: Color,
    /// Inactive agent indicator (red).
    pub agent_inactive: Color,
    /// Accent for selected tab / focus ring.
    pub accent: Color,
    /// Border for "groove" frames.
    pub groove: Color,
}

impl Palette {
    /// Build a palette from the user's `Configs` colour overrides.
    pub fn from_configs(c: &crate::data::Configs) -> Self {
        // The original's defaults when no user override is set:
        //   fore  = Tk default (system)
        //   back  = Tk default (system)
        //   entfore = Tk default
        //   entback = #fefefe
        //   listfore = Tk default
        //   listback = #ffffff
        let bg = c.back.as_deref().map(hex).unwrap_or_else(|| hex("#dcdcd5"));
        let fg = c.fore.as_deref().map(hex).unwrap_or_else(|| hex("#000000"));
        let ent_back = hex(&c.entback);
        let ent_fore = c.entfore.as_deref().map(hex).unwrap_or(fg);
        let list_back = hex(&c.listback);
        let list_fore = c.listfore.as_deref().map(hex).unwrap_or(fg);

        Self {
            bg,
            fg,
            ent_back,
            ent_fore,
            list_back,
            list_fore,
            trough: hex("#e2e2de"),
            agent_active: hex("#4caf50"),
            agent_inactive: hex("#e53935"),
            accent: hex("#3d6db5"),
            groove: hex("#9a9a96"),
        }
    }
}
