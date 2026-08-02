//! Top tab bar — modern underline-style design.
//!
//! Layout: each tab is a button with a label; the active tab has a blue
//! underline (a 3px bottom border on the active button). Inactive tabs
//! have transparent background with muted text; hover shows a light tint.

use iced::widget::{button, container, row, text};
use iced::{Alignment, Border, Color, Element, Length};

use crate::message::{Message, Tab};
use crate::state::Shellm;
use crate::theme_style;

/// Render the modern tab bar.
pub fn tab_bar(state: &Shellm) -> Element<Message> {
    let tabs = [
        (Tab::Connections, "Connections"),
        (Tab::Profiles, "Profiles"),
        (Tab::KeysAgent, "Keys & Agent"),
        (Tab::ScpBrowser, "SCP Browser"),
        (Tab::Configs, "Configs"),
    ];

    let mut btns: Vec<Element<Message>> = Vec::new();
    for (tab, label) in tabs {
        let is_active = state.active_tab == tab && !state.satellite_mode;
        let txt_color = if is_active {
            theme_style::ACCENT_PRESSED()
        } else {
            theme_style::TEXT_MUTED()
        };

        let btn = button(
            text(label)
                .size(13)
                .color(txt_color)
                .font(iced::Font {
                    weight: if is_active {
                        iced::font::Weight::Semibold
                    } else {
                        iced::font::Weight::Normal
                    },
                    ..Default::default()
                }),
        )
        .on_press(Message::SwitchTab(tab))
        .padding([10, 16])
        .style(move |t, s| {
            let mut base = theme_style::secondary_button(t, s);
            base.text_color = txt_color;
            if is_active {
                // Active: white background + accent bottom border (underline).
                base.background = Some(iced::Color::WHITE.into());
                base.text_color = theme_style::ACCENT_PRESSED();
                base.border = Border {
                    color: theme_style::BORDER(),
                    width: 1.0,
                    radius: 6.0.into(),
                };
            } else {
                // Inactive: transparent.
                base.background = match s {
                    iced::widget::button::Status::Hovered => {
                        Some(theme_style::SECONDARY().into())
                    }
                    _ => None,
                };
                base.border = Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 6.0.into(),
                };
            }
            base
        });
        btns.push(btn.into());
    }

    // Satellite toggle button (right-aligned, ghost style).
    let sat_label = if state.satellite_mode { "Exit satellite" } else { "Satellite" };
    let sat_btn = button(text(sat_label).size(12).color(theme_style::text_muted()))
        .on_press(Message::ToggleSatellite)
        .padding([8, 12])
        .style(theme_style::ghost_button);
    btns.push(sat_btn.into());

    let r = row(btns).spacing(2).align_y(Alignment::Center);

    container(r)
        .padding([4, 8])
        .width(Length::Fill)
        .style(|_t| container::Style {
            background: Some(iced::Color::WHITE.into()),
            border: Border {
                color: theme_style::BORDER(),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .into()
}
