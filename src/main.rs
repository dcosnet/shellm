//! shellm — Rust/iced port of the original Tcl/Tk secpanel 0.6.1.
//!
//! Graphical user interface for managing SSH- and SFTP-connections.

#![deny(unsafe_code)]

mod agent;
mod data;
mod dialogs;
mod keygen;
mod message;
mod profiles_export;
mod scp_browser;
mod ssh;
mod state;
mod theme;
mod theme_style;
mod update;
mod update_actions;
mod util;
mod view;
mod widgets;

use iced::Theme;

use crate::message::Message;
use crate::state::Shellm;

fn main() -> iced::Result {
    env_logger::init();
    log::info!("shellm {} starting up", data::paths::SP_VERSION);

    // Ensure the ~/.shellm/ tree exists before we try to load configs.
    let _ = data::paths::ensure_shellm_tree();

    iced::application(
        move |state: &Shellm| {
            let suffix = match state.agent_state {
                crate::agent::AgentState::None => "No Agent",
                crate::agent::AgentState::Ours => "Agent active",
                crate::agent::AgentState::External => "Agent active (external)",
            };
            format!("shellm - {suffix}")
        },
        App::update,
        App::view,
    )
    .theme(|_state| Theme::Light)
    .window(iced::window::Settings {
        // Default size chosen to fit the Profiles tab's three-column layout
        // (profiles list + SSH options + Connection fields) without
        // truncating the rightmost input fields. The Connections tab and
        // SCP browser tab also benefit from the extra width.
        size: iced::Size::new(960.0, 640.0),
        min_size: Some(iced::Size::new(800.0, 540.0)),
        resizable: true,
        decorations: true,
        ..Default::default()
    })
    .run_with(|| {
        let state = Shellm::new();
        (state, iced::Task::none())
    })
}

/// Wrapper namespace for the free functions passed to `iced::application`.
/// We do this so the call site reads naturally (`App::update`, `App::view`).
struct App;

impl App {
    fn update(state: &mut Shellm, message: Message) -> iced::Task<Message> {
        crate::update::update(state, message)
    }

    fn view(state: &Shellm) -> iced::Element<Message> {
        crate::view::view(state)
    }
}
