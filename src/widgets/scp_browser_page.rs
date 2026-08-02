//! Dual-pane SCP browser page — local on left, remote on right.
//!
//! Visual design (WinSCP-inspired but not identical):
//!   * Top bar: profile picker + Connect/Disconnect buttons + status
//!   * Two side-by-side panes (local | remote)
//!   * Each pane has: path bar, toolbar (Up/Refresh/Mkdir/Delete), file list
//!   * Center column with Upload and Download transfer buttons
//!   * Bottom: status line
//!
//! File rows show: name (bold + blue for directories), size, modified date.
//! Click to select; double-click (or Enter) to open (cd for dirs).

use iced::widget::{button, column, container, pick_list, row, scrollable, text, text_input};
use iced::{Alignment, Border, Color, Element, Font, Length, Padding};

use crate::message::Message;
use crate::scp_browser::FileEntry;
use crate::state::{ScpSide, Shellm};
use crate::theme_style;

/// Render the SCP browser tab.
pub fn view(state: &Shellm) -> Element<Message> {
    let scp = &state.scp_browser;

    // ===== Top connection bar =====
    let profile_names: Vec<String> = state.profile_order.clone();
    let current_profile = scp.connected_profile.clone();
    let profile_pick = pick_list(
        profile_names,
        current_profile,
        Message::ScpConnect,
    );

    let connect_btn = button(text("Connect").size(12))
        .on_press_maybe(scp.connected_profile.is_none().then(|| {
            // If we have a selected connection on the Connections tab, use that;
            // otherwise the pick_list drives this via Message::ScpConnect.
            Message::None
        }))
        .padding(Padding::new(8.0))
        .style(theme_style::primary_button);

    let disconnect_btn = button(text("Disconnect").size(12))
        .on_press_maybe(if scp.connected_profile.is_some() {
            Some(Message::ScpDisconnect)
        } else {
            None
        })
        .padding(Padding::new(8.0))
        .style(theme_style::secondary_button);

    let status_dot_color = if scp.connected_profile.is_some() {
        theme_style::success()
    } else {
        theme_style::text_muted()
    };
    let status_text = if scp.connected_profile.is_some() {
        format!("Connected to {}@{}:{}", scp.connected_user, scp.connected_host, scp.connected_port)
    } else {
        "Not connected".to_string()
    };

    let top_bar = container(
        row![
            text("Profile:").size(12).color(theme_style::text_muted()),
            profile_pick,
            connect_btn,
            disconnect_btn,
            iced::widget::horizontal_space().width(Length::Fill),
            theme_style::status_dot(status_dot_color, 8.0),
            text(status_text).size(12).color(theme_style::text_muted()),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .style(theme_style::card);

    // ===== Local pane =====
    let local_pane = render_pane(
        "Local",
        &scp.local_path_input,
        scp.local_selected,
        &scp.local_entries,
        Message::ScpLocalPathInputChanged,
        Message::ScpLocalGoTo,
        Message::ScpLocalUp,
        Message::ScpLocalRefresh,
        Message::ScpLocalActivate,
        ScpSide::Local,
        scp.busy,
    );

    // ===== Remote pane =====
    let remote_pane = render_pane(
        "Remote",
        &scp.remote_path_input,
        scp.remote_selected,
        &scp.remote_entries,
        Message::ScpRemotePathInputChanged,
        Message::ScpRemoteGoTo,
        Message::ScpRemoteUp,
        Message::ScpRemoteRefresh,
        Message::ScpRemoteActivate,
        ScpSide::Remote,
        scp.busy || scp.connected_profile.is_none(),
    );

    // ===== Center transfer buttons =====
    let upload_enabled = scp.local_selected.is_some() && scp.connected_profile.is_some() && !scp.busy;
    let download_enabled = scp.remote_selected.is_some() && scp.connected_profile.is_some() && !scp.busy;

    let transfer_col = column![
        button(text("Upload").size(11))
            .on_press_maybe(if upload_enabled { Some(Message::ScpUpload) } else { None })
            .padding(Padding::new(10.0))
            .style(if upload_enabled {
                theme_style::primary_button
            } else {
                theme_style::secondary_button
            }),
        text(">").size(16).color(theme_style::text_muted()),
        iced::widget::vertical_space().height(Length::Fixed(8.0)),
        button(text("Download").size(11))
            .on_press_maybe(if download_enabled { Some(Message::ScpDownload) } else { None })
            .padding(Padding::new(10.0))
            .style(if download_enabled {
                theme_style::primary_button
            } else {
                theme_style::secondary_button
            }),
        text("<").size(16).color(theme_style::text_muted()),
    ]
    .spacing(2)
    .align_x(Alignment::Center)
    .width(Length::Fixed(90.0));

    // ===== Two-pane body =====
    let body = row![
        local_pane,
        container(transfer_col).padding([40, 4]).height(Length::Fill),
        remote_pane,
    ]
    .spacing(4)
    .height(Length::Fill)
    .width(Length::Fill);

    // ===== Bottom status =====
    let status_bar = container(
        row![
            theme_style::status_dot(
                if scp.busy {
                    theme_style::accent()
                } else {
                    theme_style::success()
                },
                7.0,
            ),
            text(scp.status.as_str()).size(11).color(theme_style::text_muted()),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([6, 12])
    .width(Length::Fill)
    .style(theme_style::status_bar);

    column![top_bar, body, status_bar]
        .spacing(4)
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

/// Render one of the two panes (local or remote).
#[allow(clippy::too_many_arguments)]
fn render_pane<'a>(
    title: &'a str,
    path_input: &'a str,
    selected: Option<usize>,
    entries: &'a [FileEntry],
    on_path_input: fn(String) -> Message,
    on_go_to: Message,
    on_up: Message,
    on_refresh: Message,
    on_activate: fn(usize) -> Message,
    side: ScpSide,
    disabled: bool,
) -> Element<'a, Message> {
    // Path bar.
    let go_msg = on_go_to.clone();
    let path_bar = row![
        text_input("/", path_input)
            .on_input(on_path_input)
            .on_submit(on_go_to)
            .size(12),
        button(text("Go").size(11))
            .on_press(go_msg)
            .padding(Padding::new(6.0))
            .style(theme_style::secondary_button),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    // Toolbar.
    let up_btn = button(text("Up").size(11))
        .on_press(on_up)
        .padding(Padding::new(6.0))
        .style(theme_style::secondary_button);
    let refresh_btn = button(text("Refresh").size(11))
        .on_press(on_refresh)
        .padding(Padding::new(6.0))
        .style(theme_style::secondary_button);
    let mkdir_btn = button(text("New folder").size(11))
        .on_press(Message::ScpMkdirShow(side))
        .padding(Padding::new(6.0))
        .style(theme_style::secondary_button);
    let delete_btn = button(text("Delete").size(11))
        .on_press_maybe(match side {
            ScpSide::Local => selected.map(|_| Message::ScpLocalDelete),
            ScpSide::Remote => selected.map(|_| Message::ScpRemoteDelete),
        })
        .padding(Padding::new(6.0))
        .style(theme_style::danger_secondary_button);

    let toolbar = row![up_btn, refresh_btn, mkdir_btn, delete_btn]
        .spacing(4)
        .align_y(Alignment::Center);

    // Header row.
    let header = column![text(title).size(13).font(Font {
        weight: iced::font::Weight::Semibold,
        ..Default::default()
    }), path_bar, toolbar]
    .spacing(4);

    // File list header.
    let list_header = row![
        text("Name").size(10).color(theme_style::text_muted()).width(Length::Fill),
        text("Size").size(10).color(theme_style::text_muted()).width(Length::Fixed(70.0)),
        text("Modified").size(10).color(theme_style::text_muted()).width(Length::Fixed(110.0)),
    ]
    .spacing(8)
    .padding([4, 8])
    .width(Length::Fill);

    // File rows.
    let mut rows: Vec<Element<Message>> = vec![list_header.into()];
    if entries.is_empty() {
        rows.push(
            container(
                text("(empty)").size(11).color(theme_style::text_muted())
            )
            .padding(8)
            .center(Length::Fill)
            .into(),
        );
    } else {
        for (idx, entry) in entries.iter().enumerate() {
            let is_selected = selected == Some(idx);
            let row_el = render_file_row(entry, is_selected, on_activate(idx));
            rows.push(row_el);
        }
    }

    let list = scrollable(column(rows).spacing(0))
        .width(Length::Fill)
        .height(Length::Fill);

    let pane = container(
        column![header, list].spacing(4)
    )
    .padding(8)
    .style(theme_style::card)
    .width(Length::Fill)
    .height(Length::Fill);

    if disabled {
        // Overlay a dimmed "Not connected" hint on the remote pane.
        container(pane)
            .style(|_t| container::Style {
                background: Some(Color::from_rgba8(0xF8, 0xFA, 0xFC, 0.7).into()),
                ..Default::default()
            })
            .into()
    } else {
        pane.into()
    }
}

/// Render a single file row in a pane. `on_activate` is the message sent when
/// the row is clicked — it should select the entry and (if it's a directory)
/// navigate into it.
fn render_file_row(entry: &FileEntry, is_selected: bool, on_activate: Message) -> Element<Message> {
    // Directory: blue, bold. File: regular text. Symlink: cyan.
    let name_color = if entry.is_dir {
        theme_style::accent_pressed()
    } else if entry.is_symlink {
        Color::from_rgb8(0x08, 0x91, 0x91)
    } else {
        theme_style::text_color()
    };
    let weight = if entry.is_dir {
        iced::font::Weight::Semibold
    } else {
        iced::font::Weight::Normal
    };

    // Icon: we use ASCII markers to avoid font-coverage issues with Unicode
    // glyphs (the default iced font lacks many arrow/diamond characters,
    // which would render as tofu boxes). Directories get `[DIR]`, symlinks
    // get `[LNK]`, the parent entry gets `[..]`.
    let icon_text = if entry.is_parent() {
        "[..]".to_string()
    } else if entry.is_dir {
        "[DIR]".to_string()
    } else if entry.is_symlink {
        "[LNK]".to_string()
    } else {
        "     ".to_string()
    };

    let display_name = if entry.is_parent() {
        "..".to_string()
    } else {
        entry.name.clone()
    };

    let name_row = row![
        text(icon_text).size(11).color(name_color),
        text(display_name).size(12).color(name_color).font(Font {
            weight,
            ..Default::default()
        }),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let row_content = row![
        name_row.width(Length::Fill),
        text(entry.display_size()).size(11).color(theme_style::text_muted()).width(Length::Fixed(70.0)),
        text(entry.modified.as_str()).size(10).color(theme_style::text_muted()).width(Length::Fixed(110.0)),
    ]
    .spacing(8)
    .padding([4, 8])
    .width(Length::Fill)
    .align_y(Alignment::Center);

    let b = button(row_content)
        .on_press(on_activate)
        .padding(0)
        .style(move |t, s| {
            let mut base = theme_style::ghost_button(t, s);
            if is_selected {
                base.background = Some(theme_style::accent_tint_color().into());
                base.border = Border {
                    color: theme_style::accent(),
                    width: 1.0,
                    radius: 4.0.into(),
                };
            }
            base
        });
    b.into()
}
