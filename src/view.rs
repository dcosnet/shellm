//! Top-level view — modern main window layout.

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::dialogs;
use crate::message::{Message, Tab};
use crate::state::Shellm;
use crate::theme_style;
use crate::widgets::{configs_page, connections_page, keys_agent_page, profiles_page, tab_bar};

pub fn view(state: &Shellm) -> Element<Message> {
    // Tab bar (hidden in satellite mode).
    let tabs = tab_bar(state);

    // Active page content.
    let page: Element<Message> = if state.satellite_mode {
        satellite_view(state)
    } else {
        match state.active_tab {
            Tab::Connections => connections_page::view(state),
            Tab::Profiles => profiles_page::view(state),
            Tab::KeysAgent => keys_agent_page::view(state),
            Tab::Configs => configs_page::view(state),
            Tab::ScpBrowser => crate::widgets::scp_browser_page::view(state),
        }
    };

    // ===== Status bar: dot + status text (left), agent pill (right) =====
    let agent_label = state.agent_state.label();
    let agent_active = state.agent_state.is_active();
    let dot_color = if agent_active {
        theme_style::SUCCESS()
    } else {
        theme_style::DANGER()
    };

    let status_dot = theme_style::status_dot(dot_color, 8.0);

    let status_left = container(
        row![status_dot, text(state.status.as_str()).size(12).color(theme_style::text_muted())]
            .spacing(8)
            .align_y(Alignment::Center),
    )
    .padding([6, 12])
    .width(Length::Fill)
    .style(theme_style::status_bar);

    let agent_pill = container(
        row![
            theme_style::status_dot(dot_color, 7.0),
            text(agent_label).size(11).color(if agent_active {
                Color::from_rgb8(0x16, 0x6E, 0x35)
            } else {
                Color::from_rgb8(0x99, 0x1B, 0x1B)
            }),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([4, 10])
    .style(move |t| {
        if agent_active {
            theme_style::success_tint(t)
        } else {
            theme_style::danger_tint(t)
        }
    });

    let status_right = container(agent_pill)
        .padding([4, 8])
        .width(Length::Fixed(220.0))
        .style(theme_style::status_bar);

    let status_bar = row![status_left, status_right]
        .spacing(0)
        .align_y(Alignment::Center);

    // ===== Menu bar =====
    let menu = row![
        menu_button("History", Message::OpenHistory),
        menu_button("Trace", Message::OpenTrace),
        menu_button("Export", Message::ExportProfileShow),
        menu_button("Remote", Message::RemoteAcctOpen),
        menu_button("Colors", Message::OpenColors),
        menu_button("Fonts", Message::OpenFonts),
        menu_button("Protect", Message::ProtectDataPassphraseShow),
        menu_button("About", Message::OpenAbout),
        iced::widget::horizontal_space().width(Length::Fill),
        menu_button_danger("Exit", Message::Exit),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    let menu_container = container(menu)
        .padding([4, 8])
        .width(Length::Fill)
        .style(theme_style::menu_bar);

    let main: Element<Message> = column![menu_container, tabs, page, status_bar]
        .spacing(0)
        .height(Length::Fill)
        .width(Length::Fill)
        .into();

    // Compose with any visible dialog overlays.
    dialogs::overlay(main, state)
}

/// The satellite mini-window content.
fn satellite_view(state: &Shellm) -> Element<Message> {
    let agent_label = state.agent_state.label();
    let is_active = state.agent_state.is_active();
    let dot_color = if is_active {
        theme_style::SUCCESS()
    } else {
        theme_style::DANGER()
    };

    let mut items: Vec<Element<Message>> = Vec::new();
    items.push(
        text("Quick connect")
            .size(11)
            .color(theme_style::text_muted())
            .into(),
    );
    for (idx, name) in state.profile_order.iter().enumerate() {
        if let Some(p) = state.profiles.get(name) {
            let line = p.display_line();
            items.push(
                button(text(line).size(12))
                    .on_press(Message::ConnectionActivated(idx))
                    .padding(Padding::new(6.0))
                    .width(Length::Fill)
                    .style(theme_style::ghost_button)
                    .into(),
            );
        }
    }

    let list = iced::widget::scrollable(iced::widget::column(items).spacing(1))
        .width(Length::Fill)
        .height(Length::Fill);

    let indicator = container(
        row![
            theme_style::status_dot(dot_color, 10.0),
            text(agent_label).size(12).color(if is_active {
                Color::from_rgb8(0x16, 0x6E, 0x35)
            } else {
                Color::from_rgb8(0x99, 0x1B, 0x1B)
            })
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding(8)
    .width(Length::Fill)
    .center(Length::Fill)
    .style(move |t| {
        if is_active {
            theme_style::success_tint(t)
        } else {
            theme_style::danger_tint(t)
        }
    });

    let back_btn = button(text("Back to main").size(11))
        .on_press(Message::ToggleSatellite)
        .padding(Padding::new(6.0))
        .width(Length::Fill)
        .style(theme_style::secondary_button);

    column![
        indicator,
        container(list).padding(8).style(theme_style::card),
        container(back_btn).padding(4),
    ]
    .spacing(0)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn menu_button(label: &str, msg: Message) -> iced::widget::Button<Message> {
    button(text(label).size(12).color(theme_style::text_color()))
        .on_press(msg)
        .padding(Padding::new(6.0))
        .style(theme_style::ghost_button)
}

fn menu_button_danger(label: &str, msg: Message) -> iced::widget::Button<Message> {
    button(text(label).size(12).color(theme_style::danger()))
        .on_press(msg)
        .padding(Padding::new(6.0))
        .style(theme_style::ghost_button)
}
