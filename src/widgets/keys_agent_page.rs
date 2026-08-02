//! Keys/Agent page — modern card-based layout.

use iced::widget::{button, checkbox, column, container, row, scrollable, text};
use iced::{Element, Length, Padding};

use crate::message::{AgentAction, Message};
use crate::state::Shellm;
use crate::theme_style;

pub fn view(state: &Shellm) -> Element<Message> {
    // ===== Key handling panel =====
    let key_panel = container(
        column![
            section_label("Key handling"),
            action_button("Manage keypairs", Message::OpenKeygenDialog, false),
            action_button("Manage hostkeys", Message::OpenHostkeysDialog, false),
            action_button("Distribute public keys", Message::OpenKeydistWizard, false),
        ]
        .spacing(6),
    )
    .padding(12)
    .style(theme_style::card)
    .width(Length::Fill);

    // ===== SSH-Agent panel =====
    let mut ident_items: Vec<Element<Message>> = Vec::new();
    for (idx, id) in state.identities.iter().enumerate() {
        ident_items.push(
            row![
                text(id.as_str()).size(12).width(Length::Fill),
                button(text("Remove").size(11))
                    .on_press(Message::ManageAgent(AgentAction::RemoveIdentity(idx)))
                    .padding(Padding::new(4.0))
                    .style(theme_style::danger_secondary_button),
            ]
            .spacing(6)
            .align_y(iced::Alignment::Center)
            .into(),
        );
    }
    if ident_items.is_empty() {
        ident_items.push(
            text("No identities loaded")
                .size(11)
                .color(theme_style::text_muted())
                .into(),
        );
    }

    let idents_scroll = scrollable(column(ident_items).spacing(2))
        .width(Length::Fill)
        .height(Length::Fixed(120.0));

    let launcher_checked = state.configs.launcher;
    let agent_panel = container(
        column![
            section_label("SSH-Agent"),
            checkbox("Launch agent at startup", launcher_checked)
                .on_toggle(Message::LauncherToggled)
                .size(13),
            action_button("Launch agent", Message::ManageAgent(AgentAction::Launch), true),
            action_button("Add identity", Message::ManageAgent(AgentAction::AddIdentity), false),
            row![
                action_button("Set def. ident.", Message::ManageAgent(AgentAction::SetDefIdent), false),
                action_button("Remove def. ident.", Message::ManageAgent(AgentAction::RmDefIdent), false),
            ].spacing(4),
            action_button("Agent info", Message::ManageAgent(AgentAction::Info), false),
            danger_action_button("Kill agent", Message::ManageAgent(AgentAction::Kill)),
            section_label("Loaded identities"),
            idents_scroll,
        ]
        .spacing(6),
    )
    .padding(12)
    .style(theme_style::card)
    .width(Length::Fill);

    let body = row![key_panel, agent_panel]
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill);

    column![
        text("Keys & Agent").size(16).font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..Default::default()
        }),
        body
    ]
    .spacing(8)
    .into()
}

fn section_label(s: &str) -> iced::widget::Text<'static> {
    text(s.to_string())
        .size(11)
        .color(theme_style::text_muted())
        .font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..Default::default()
        })
}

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

fn danger_action_button(label: &str, msg: Message) -> Element<Message> {
    let b = button(text(label).size(12))
        .on_press(msg)
        .padding(Padding::new(8.0))
        .width(Length::Fill)
        .style(theme_style::danger_button);
    b.into()
}
