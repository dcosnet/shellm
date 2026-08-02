//! Configurations page — modern card-based layout with availability indicators.

use iced::widget::{button, column, container, pick_list, row, text, text_input};
use iced::{Alignment, Element, Length, Padding};

use crate::data::{ScpBackend, SftpClient, TerminalKind};
use crate::message::{ConfigBin, Message};
use crate::state::Shellm;
use crate::theme_style;

pub fn view(state: &Shellm) -> Element<Message> {
    let c = &state.configs;

    let mut rows: Vec<Element<Message>> = Vec::new();

    // Section: External binaries.
    rows.push(section_label("External programs").into());

    for &bin in ConfigBin::all() {
        let val: String = match bin {
            ConfigBin::Ssh => c.sshbin.clone(),
            ConfigBin::Keygen => c.keygenbin.clone(),
            ConfigBin::Agent => c.agentbin.clone(),
            ConfigBin::Add => c.addbin.clone(),
            ConfigBin::Askpass => c.askpassbin.clone(),
            ConfigBin::Scp => c.scpbin.clone(),
            ConfigBin::Browser => c.browserbin.clone(),
        };
        let input = text_input(bin.label(), &val)
            .on_input(move |s| Message::ConfigBinChanged(bin, s))
            .size(13);
        let browse_btn = button(text("Browse").size(11))
            .on_press(Message::BrowseConfigBin(bin))
            .padding(Padding::new(6.0))
            .style(theme_style::secondary_button);
        rows.push(
            row![
                text(bin.label())
                    .size(12)
                    .width(Length::Fixed(120.0))
                    .color(theme_style::text_muted()),
                input,
                browse_btn,
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .into(),
        );
    }

    // Section: Terminal emulator.
    rows.push(iced::widget::vertical_space().height(Length::Fixed(8.0)).into());
    rows.push(section_label("Terminal emulator").into());

    let term_kinds: Vec<TerminalKind> = TerminalKind::all().to_vec();
    let term_pick = pick_list(term_kinds, Some(c.termver), |t| {
        Message::ConfigTerminalChanged(t)
    });
    let detected = TerminalKind::detect_default();
    let detected_label = format!("Auto-detected: {}", detected.label());
    rows.push(
        row![
            text("Terminal")
                .size(12)
                .width(Length::Fixed(120.0))
                .color(theme_style::text_muted()),
            term_pick,
            text(detected_label).size(11).color(theme_style::text_muted()),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
    );

    // List which terminals are actually available on PATH.
    let mut available: Vec<&'static str> = Vec::new();
    let mut unavailable: Vec<&'static str> = Vec::new();
    for k in TerminalKind::all() {
        if k.is_available() {
            available.push(k.label());
        } else {
            unavailable.push(k.label());
        }
    }
    rows.push(
        row![
            text("Available:")
                .size(11)
                .color(theme_style::text_muted()),
            text(available.join(", ")).size(11),
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .into(),
    );
    let _ = unavailable;

    // Section: External SFTP client (for the "External SFTP" context-menu
    // action — the built-in SCP browser does not use this; it uses scp+ssh
    // directly).
    rows.push(iced::widget::vertical_space().height(Length::Fixed(8.0)).into());
    rows.push(section_label("External SFTP client").into());

    let sftp_opts: Vec<SftpClient> = SftpClient::all().to_vec();
    let sftp_pick = pick_list(sftp_opts, Some(c.sftpbin), |s| Message::ConfigSftpChanged(s));
    rows.push(
        row![
            text("External SFTP")
                .size(12)
                .width(Length::Fixed(120.0))
                .color(theme_style::text_muted()),
            sftp_pick,
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
    );
    rows.push(
        text("Used only by the \"External SFTP\" context-menu action, which launches a \
              standalone GUI client (FileZilla, Nautilus, Konqueror) via an sftp:// URL. \
              The built-in SCP browser tab uses scp+ssh directly and does not need this.")
            .size(10)
            .color(theme_style::text_muted())
            .into(),
    );

    // Section: SCP browser backend.
    rows.push(iced::widget::vertical_space().height(Length::Fixed(8.0)).into());
    rows.push(section_label("SCP browser backend").into());

    let scp_backends = vec![ScpBackend::Scp, ScpBackend::Sftp];
    let scp_pick = pick_list(
        scp_backends,
        Some(c.scp_backend),
        |b| Message::ConfigScpBackendChanged(b),
    );
    rows.push(
        row![
            text("SCP backend")
                .size(12)
                .width(Length::Fixed(120.0))
                .color(theme_style::text_muted()),
            scp_pick,
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
    );
    rows.push(
        text("Default is `scp + ssh` — uses ssh for remote ls/mkdir/rm and scp for transfers. \
              Switch to `sftp -b -` only if your sshd restricts shell access (e.g. \
              `ForceCommand internal-sftp`).")
            .size(10)
            .color(theme_style::text_muted())
            .into(),
    );

    // Save button.
    rows.push(iced::widget::vertical_space().height(Length::Fixed(12.0)).into());
    rows.push(
        button(text("Save configuration").size(13))
            .on_press(Message::SaveConfigs)
            .padding(Padding::new(10.0))
            .style(theme_style::primary_button)
            .into(),
    );

    let body = container(column(rows).spacing(4))
        .padding(16)
        .style(theme_style::card)
        .width(Length::Fill);

    column![
        text("Configurations").size(16).font(iced::Font {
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
