//! Connections page — modern card-based list of profiles + action buttons.

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Border, Element, Length, Padding};

use crate::message::{Message, MultiConnectMode};
use crate::state::Shellm;
use crate::theme_style;

/// Render the Connections page.
pub fn view(state: &Shellm) -> Element<Message> {
    // ===== List of connections (left, fills available width) =====
    let mut list_items: Vec<Element<Message>> = Vec::new();
    for (idx, name) in state.profile_order.iter().enumerate() {
        if let Some(p) = state.profiles.get(name) {
            let is_selected = state.selected_connections.contains(&idx);
            let line = p.display_line();
            let host_label = if p.host.is_empty() {
                "(no host configured)".to_string()
            } else {
                format!("{}@{}:{}", p.user, p.host, p.port)
            };

            // Each row is a button with a two-line layout.
            let title_text = text(line).size(13).font(iced::Font {
                weight: if is_selected {
                    iced::font::Weight::Semibold
                } else {
                    iced::font::Weight::Normal
                },
                ..Default::default()
            });
            let sub_text = text(host_label).size(11).color(theme_style::text_muted());
            let content = column![title_text, sub_text].spacing(2);

            let btn = button(content)
                .on_press(Message::ConnectionSelected(idx))
                .padding(Padding::new(10.0))
                .width(Length::Fill)
                .style(move |t, s| {
                    if is_selected {
                        theme_style::ghost_button_selected(t, s)
                    } else {
                        theme_style::ghost_button(t, s)
                    }
                });
            list_items.push(btn.into());
        }
    }

    if list_items.is_empty() {
        list_items.push(
            container(
                column![
                    text("No connections configured").size(13).color(theme_style::text_muted()),
                    text("Switch to the Profiles tab to create one.")
                        .size(11)
                        .color(theme_style::text_muted()),
                ]
                .spacing(4),
            )
            .padding(20)
            .center(Length::Fill)
            .into(),
        );
    }

    let list = scrollable(column(list_items).spacing(2))
        .width(Length::Fill)
        .height(Length::Fill);

    // ===== Action buttons (right column) =====
    let connect_btn = action_button("Connect", Message::ConnectSelected, true);
    let scp_btn = action_button("SCP", Message::ConnectScpSelected, false);
    let multi_cssh = action_button(
        "Multi (cssh)",
        Message::MultiConnect(MultiConnectMode::Cssh),
        false,
    );
    let multi_xterm = action_button(
        "Multi (xterm)",
        Message::MultiConnect(MultiConnectMode::Multixterm),
        false,
    );
    let new_btn = action_button("New", Message::NewConnection, false);
    let edit_btn = action_button("Edit", Message::EditSelectedConnection, false);
    let delete_btn = danger_action_button("Delete", Message::DeleteSelectedConnection);

    let button_col = column![
        connect_btn,
        scp_btn,
        multi_cssh,
        multi_xterm,
        iced::widget::vertical_space().height(Length::Fixed(8.0)),
        new_btn,
        edit_btn,
        delete_btn,
    ]
    .spacing(4)
    .width(Length::Fixed(140.0));

    // ===== Body: list + button column =====
    let list_panel = container(list)
        .padding(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme_style::card);

    let body = row![list_panel, container(button_col).padding(8)]
        .spacing(8)
        .align_y(Alignment::Start)
        .width(Length::Fill)
        .height(Length::Fill);

    let _ = Border::default; // silence unused import warning
    column![text("Connections").size(16).font(iced::Font {
        weight: iced::font::Weight::Semibold,
        ..Default::default()
    }), body]
        .spacing(8)
        .into()
}

/// Standard action button — secondary style by default, primary when emphasized.
fn action_button(label: &str, msg: Message, emphasized: bool) -> Element<Message> {
    let b = button(text(label).size(12))
        .on_press(msg)
        .padding(Padding::new(8.0))
        .width(Length::Fill)
        .style(if emphasized {
            theme_style::primary_button
        } else {
            theme_style::secondary_button
        });
    b.into()
}

/// Danger action button (red).
fn danger_action_button(label: &str, msg: Message) -> Element<Message> {
    let b = button(text(label).size(12))
        .on_press(msg)
        .padding(Padding::new(8.0))
        .width(Length::Fill)
        .style(theme_style::danger_button);
    b.into()
}
