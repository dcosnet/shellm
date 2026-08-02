//! Convenience re-exports of widget style functions and palette colors.
//!
//! Palette colors are exposed as functions (because `Color::from_rgb8` is
//! not `const fn` in iced 0.13).

// Style functions — only the ones actually used in the codebase.
pub use crate::widgets::styles::{
    card, danger_button, danger_secondary_button,
    danger_tint, ghost_button, ghost_button_selected,
    groove_container, icon_button, menu_bar, modal_panel, primary_button,
    secondary_button, status_bar, success_tint, tab_button_active,
    tk_button,
};

// snake_case palette color functions — only the ones actually used.
pub use crate::widgets::styles::{
    accent, accent_pressed, accent_tint_color,
    danger, success,
    text_color, text_muted,
};

// UPPERCASE aliases — only the ones actually used as `theme_style::ACCENT()` etc.
#[allow(non_snake_case)]
pub use crate::widgets::styles::{
    accent_pressed as ACCENT_PRESSED, border_color as BORDER,
    danger as DANGER, secondary_bg as SECONDARY,
    success as SUCCESS, text_muted as TEXT_MUTED,
};

/// Colored dot widget (replaces Unicode `●` glyphs that render as tofu).
pub use crate::widgets::styles::status_dot;
