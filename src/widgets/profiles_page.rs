//! Profiles editor page — modern card-based layout.

use iced::widget::{button, checkbox, column, container, pick_list, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length, Padding};

use crate::data::{Algo, IpVer, SshVer};
use crate::message::{Message, ProfileCheckbox};
use crate::state::Shellm;
use crate::theme_style;

/// Render the Profiles editor page.
pub fn view(state: &Shellm) -> Element<Message> {
    let p = &state.editing_profile;

    // ===== Left column: profiles list =====
    let mut profile_items: Vec<Element<Message>> = Vec::new();
    for (idx, name) in state.profile_order.iter().enumerate() {
        if let Some(pr) = state.profiles.get(name) {
            let title = pr.title.clone();
            let host_line = if pr.host.is_empty() {
                "(no host)".to_string()
            } else {
                format!("{}@{}", pr.user, pr.host)
            };
            let is_selected = state.editing_profile_name == *name;

            let content = column![
                text(title).size(12).font(iced::Font {
                    weight: if is_selected {
                        iced::font::Weight::Semibold
                    } else {
                        iced::font::Weight::Normal
                    },
                    ..Default::default()
                }),
                text(host_line).size(10).color(theme_style::text_muted()),
            ]
            .spacing(2);

            let btn = button(content)
                .on_press(Message::ProfileSelected(idx))
                .padding(Padding::new(8.0))
                .width(Length::Fill)
                .style(move |t, s| {
                    if is_selected {
                        theme_style::ghost_button_selected(t, s)
                    } else {
                        theme_style::ghost_button(t, s)
                    }
                });
            profile_items.push(btn.into());
        }
    }

    let profile_list = scrollable(column(profile_items).spacing(2))
        .width(Length::Fill)
        .height(Length::Fill);

    let name_input = text_input("Profile filename", &state.editing_profile_name)
        .on_input(Message::ProfileNameChanged)
        .size(13);

    let save_btn = action_button("Save", Message::SaveProfile, true);
    let del_btn = danger_action_button("Delete", Message::DeleteProfile);
    let load_btn = action_button("Load", Message::LoadProfile, false);
    let new_btn = action_button("New", Message::NewProfile, false);

    let left_panel = container(
        column![
            text("Profiles").size(13).color(theme_style::text_muted()),
            profile_list,
            text("Filename:").size(11).color(theme_style::text_muted()),
            name_input,
            row![save_btn, del_btn, load_btn, new_btn].spacing(4),
        ]
        .spacing(6),
    )
    .padding(12)
    .style(theme_style::card)
    .width(Length::Fill);

    // ===== Right column: checkboxes (options) + text fields =====
    let options_col = column![
        section_label("SSH options"),
        checkbox("No agent forwarding", p.noagentforward)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::NoAgentForward, v))
            .size(13),
        checkbox("No X11 forwarding", p.x11forward)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::NoX11Forward, v))
            .size(13),
        checkbox("Strict hostkey check", p.stricthost)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::StrictHost, v))
            .size(13),
        checkbox("No priv. source port", p.nopriv)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::NoPrivPort, v))
            .size(13),
        checkbox("Fork into background", p.fork)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::Fork, v))
            .size(13),
        checkbox("Quiet", p.quiet)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::Quiet, v))
            .size(13),
        checkbox("Verbose", p.verbose)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::Verbose, v))
            .size(13),
        checkbox("Wait after connection", p.connwait)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::ConnWait, v))
            .size(13),
        checkbox("Terminal iconified", p.termicon)
            .on_toggle(|v| Message::ProfileCheckboxChanged(ProfileCheckbox::TermIcon, v))
            .size(13),
    ]
    .spacing(6);

    let options_panel = container(options_col).padding(12).style(theme_style::card);

    // Text fields.
    let title_input = text_input("Title", &p.title).on_input(Message::ProfileTitleChanged).size(13);
    let host_input = text_input("Host", &p.host).on_input(Message::ProfileHostChanged).size(13);
    let user_input = text_input("User", &p.user).on_input(Message::ProfileUserChanged).size(13);
    let ask_user_check = checkbox("Ask", p.askuserspec)
        .on_toggle(Message::ProfileAskUserToggled)
        .size(13);
    let port_input = text_input("Port", &p.port.to_string()).on_input(Message::ProfilePortChanged).size(13);
    let cmd_input = text_input("Exec", &p.command).on_input(Message::ProfileCommandChanged).size(13);
    let noexec_check = checkbox("No Exec", p.noexec)
        .on_toggle(Message::ProfileNoExecToggled)
        .size(13);
    let subsys_input = text_input("Subsys", &p.subsys).on_input(Message::ProfileSubsysChanged).size(13);
    let ident_input = text_input("Identity", &p.identity.to_string_lossy())
        .on_input(Message::ProfileIdentityChanged)
        .size(13);
    let ident_btn = browse_button(Message::BrowseIdentity);
    let cfg_input = text_input("Cfg-file", &p.cfgfile.to_string_lossy())
        .on_input(Message::ProfileCfgfileChanged)
        .size(13);
    let cfg_btn = browse_button(Message::BrowseCfgfile);

    let algo_opts: Vec<Algo> = Algo::ALL.to_vec();
    let algo_pick = pick_list(algo_opts, Some(p.algo), |a| {
        Message::ProfileAlgoChanged(a.as_str().to_string())
    });

    let compress_check = checkbox("Compression", p.compress)
        .on_toggle(Message::ProfileCompressToggled)
        .size(13);
    let compval_row = row![
        text("Level:").size(12).color(theme_style::text_muted()),
        text(p.compressval.to_string()).size(12),
    ]
    .spacing(4)
    .align_y(Alignment::Center);
    let compval_input = text_input("0-9", &p.compressval.to_string())
        .on_input(|s| Message::ProfileCompressValChanged(s.parse().unwrap_or(0)))
        .size(13)
        .width(Length::Fixed(50.0));

    let fields_col = column![
        section_label("Connection"),
        field_row("Title", title_input.into()),
        field_row("Host", host_input.into()),
        row![
            text("User:").size(12).width(Length::Fixed(70.0)).color(theme_style::text_muted()),
            user_input,
            ask_user_check,
        ].spacing(4).align_y(Alignment::Center),
        field_row("Port", port_input.into()),
        row![
            text("Exec:").size(12).width(Length::Fixed(70.0)).color(theme_style::text_muted()),
            cmd_input,
            noexec_check,
        ].spacing(4).align_y(Alignment::Center),
        field_row("Subsys", subsys_input.into()),
        row![
            text("Identity:").size(12).width(Length::Fixed(70.0)).color(theme_style::text_muted()),
            ident_input,
            ident_btn,
        ].spacing(4).align_y(Alignment::Center),
        row![
            text("Cfg-file:").size(12).width(Length::Fixed(70.0)).color(theme_style::text_muted()),
            cfg_input,
            cfg_btn,
        ].spacing(4).align_y(Alignment::Center),
        row![
            text("Algo:").size(12).width(Length::Fixed(70.0)).color(theme_style::text_muted()),
            algo_pick,
        ].spacing(4).align_y(Alignment::Center),
        row![compress_check, compval_row, compval_input].spacing(6).align_y(Alignment::Center),
    ]
    .spacing(6);

    let fields_panel = container(fields_col).padding(12).style(theme_style::card);

    // SSH/IP version pickers + forwards.
    let sshver_pick = pick_list(
        vec![SshVer::V1, SshVer::V2],
        Some(p.sshverconnect),
        |v| Message::ProfileSshVerChanged(if v == SshVer::V1 { 1 } else { 2 }),
    );
    let ipver_pick = pick_list(
        vec![IpVer::V4, IpVer::V6],
        Some(p.ipverconnect),
        |v| Message::ProfileIpVerChanged(if v == IpVer::V6 { 6 } else { 4 }),
    );

    let gateway_check = checkbox("Run as gateway", p.gateway)
        .on_toggle(Message::ProfileGatewayToggled)
        .size(13);

    let lf_btn = action_button("Local forwards", Message::OpenLocalForwards, false);
    let rf_btn = action_button("Remote forwards", Message::OpenRemoteForwards, false);

    let forwards_panel = container(
        column![
            section_label("Forwarding & version"),
            row![lf_btn, rf_btn].spacing(4),
            gateway_check,
            row![
                text("SSH:").size(12).color(theme_style::text_muted()),
                sshver_pick,
                text("IP:").size(12).color(theme_style::text_muted()),
                ipver_pick,
            ].spacing(6).align_y(Alignment::Center),
        ]
        .spacing(6),
    )
    .padding(12)
    .style(theme_style::card);

    let right_panel = column![row![options_panel, fields_panel].spacing(8), forwards_panel].spacing(8);

    let body = row![left_panel, right_panel]
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill);

    column![
        text("Profiles").size(16).font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..Default::default()
        }),
        body
    ]
    .spacing(8)
    .into()
}

/// A small grey uppercase section label.
fn section_label(s: &str) -> iced::widget::Text<'static> {
    text(s.to_string())
        .size(11)
        .color(theme_style::text_muted())
        .font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..Default::default()
        })
}

/// A field row: small grey label on the left, input on the right.
fn field_row<'a>(label: &str, input: Element<'a, Message>) -> Element<'a, Message> {
    row![
        text(label.to_string())
            .size(12)
            .width(Length::Fixed(70.0))
            .color(theme_style::text_muted()),
        input,
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .into()
}

/// Small icon-style "..." button for opening file pickers.
fn browse_button<'a>(msg: Message) -> iced::widget::Button<'a, Message> {
    button(text("...").size(12))
        .on_press(msg)
        .padding(Padding::new(4.0))
        .style(theme_style::icon_button)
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
