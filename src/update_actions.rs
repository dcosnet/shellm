//! Composite update actions: connect, scp, multi-connect, agent management.

use crate::data::history::{append, HistCategory, HistoryEntry};
use crate::message::{AgentAction, FilePickPurpose, Message, MultiConnectMode, Tab};
use crate::state::{hostname, PendingOp, Shellm};
use crate::ssh::{launch_ssh, launch_sftp};
use std::path::PathBuf;

/// Launch ssh for every selected connection. If any selected profile has
/// `askuserspec` set, we open the ask-for-user modal first and defer the
/// connect until the user submits a value.
pub fn connect_selected(state: &mut Shellm) -> iced::Task<Message> {
    let selected: Vec<String> = state
        .selected_connections
        .iter()
        .filter_map(|&i| state.connection_name_at(i).cloned())
        .collect();

    if selected.is_empty() {
        state.set_status("No entry selected");
        return iced::Task::none();
    }

    // If any profile needs an interactive user prompt, open the modal and
    // stop. The modal's submit handler will re-enter `connect_for_profile`
    // for that specific profile.
    for name in &selected {
        if let Some(p) = state.profiles.get(name) {
            if p.askuserspec {
                state.ask_user_modal = crate::state::AskUserModalState {
                    visible: true,
                    prompt: format!("Login for '{}':", p.title),
                    value: String::new(),
                    pending: Some(PendingOp::ConnectForProfile { profile_name: name.clone() }),
                };
                return iced::Task::none();
            }
        }
    }

    // No prompts needed — launch all.
    let local_host = hostname();
    let mut launched_any = false;
    for name in selected {
        if let Some(p) = state.profiles.get(&name).cloned() {
            if let Err(e) = launch_one_profile(state, &p, &local_host) {
                state.set_status(format!("Launch failed: {e}"));
            } else {
                launched_any = true;
            }
        }
    }
    if launched_any {
        state.set_status("Connection launched");
    }
    iced::Task::none()
}

/// Continue a deferred connect after the user submitted a username via the
/// ask-for-user modal.
pub fn connect_for_profile_with_user(state: &mut Shellm, profile_name: &str, user: &str) {
    let Some(mut p) = state.profiles.get(profile_name).cloned() else {
        state.set_status(format!("Profile '{profile_name}' not found"));
        return;
    };
    p.user = user.to_string();
    p.askuserspec = false;
    let local_host = hostname();
    if let Err(e) = launch_one_profile(state, &p, &local_host) {
        state.set_status(format!("Launch failed: {e}"));
    } else {
        state.set_status("Connection launched");
    }
}

/// Launch a single profile (already resolved — no `<ASKFORUSER>`).
fn launch_one_profile(state: &mut Shellm, p: &crate::data::Profile, local_host: &str) -> Result<(), String> {
    let cmd = crate::ssh::build_ssh_command(p, &state.configs, local_host);
    launch_ssh(
        &state.configs,
        &p.title,
        &cmd,
        p.termicon,
        p.connwait,
    ).map_err(|e| e.to_string())?;
    let _ = append(&HistoryEntry::new(
        HistCategory::SshConnect,
        format!("{} ({}@{}:{})", p.title, p.user, p.host, p.port),
    ));
    let _ = crate::data::history::append_trace(&cmd.to_shell_line());
    Ok(())
}

/// Open the SCP browser tab for the selected connection. This is the
/// default file-transfer action — the SCP browser uses `scp`+`ssh` under
/// the hood (with an opt-in `sftp -b -` backend for restricted sshd
/// configs).
pub fn connect_scp(state: &mut Shellm) -> iced::Task<Message> {
    let selected: Vec<String> = state
        .selected_connections
        .iter()
        .filter_map(|&i| state.connection_name_at(i).cloned())
        .collect();

    if selected.is_empty() {
        state.set_status("No entry selected");
        return iced::Task::none();
    }

    // Switch to the SCP browser tab so the user can interact with the
    // dual-pane file manager. The SCP browser has its own profile picker
    // and Connect button; the user selects the profile there too.
    state.active_tab = Tab::ScpBrowser;
    state.set_status("SCP browser opened — pick a profile and click Connect");
    iced::Task::none()
}

/// Launch the configured external SFTP GUI client (FileZilla, Nautilus,
/// Konqueror) for every selected connection. This is the opt-in alternative
/// to the built-in SCP browser — use it when you prefer a standalone GUI
/// client. The external client is launched via an `sftp://` URL.
pub fn launch_external_sftp(state: &mut Shellm) -> iced::Task<Message> {
    let selected: Vec<String> = state
        .selected_connections
        .iter()
        .filter_map(|&i| state.connection_name_at(i).cloned())
        .collect();

    if selected.is_empty() {
        state.set_status("No entry selected");
        return iced::Task::none();
    }

    for name in selected {
        let Some(p) = state.profiles.get(&name).cloned() else { continue };
        let user = if p.user.is_empty() { std::env::var("USER").unwrap_or_default() } else { p.user.clone() };
        let url = format!("sftp://{}@{}:{}", user, p.host, p.port);
        let _ = launch_sftp(&state.configs, &url);
        let _ = append(&HistoryEntry::new(HistCategory::SftpConnect, url));
    }
    state.set_status("External SFTP client launched");
    iced::Task::none()
}

/// Multi-connect (cssh or multixterm).
pub fn multi_connect(state: &mut Shellm, mode: MultiConnectMode) -> iced::Task<Message> {
    let selected: Vec<String> = state
        .selected_connections
        .iter()
        .filter_map(|&i| state.connection_name_at(i).cloned())
        .collect();

    if selected.is_empty() {
        state.set_status("No entry selected");
        return iced::Task::none();
    }

    let mut hosts = Vec::new();
    for name in &selected {
        if let Some(p) = state.profiles.get(name) {
            let user = if p.user.is_empty() { std::env::var("USER").unwrap_or_default() } else { p.user.clone() };
            hosts.push(format!("{}@{}:{}", user, p.host, p.port));
        }
    }

    let (prog, args): (&str, Vec<String>) = match mode {
        MultiConnectMode::Cssh => ("cssh", hosts.clone()),
        MultiConnectMode::Multixterm => {
            let mut a = vec!["-xc".to_string(), "ssh %n".to_string()];
            a.extend(hosts.clone());
            ("multixterm", a)
        }
    };

    if crate::data::paths::which(prog).is_none() {
        state.set_status(format!("{prog} not found on PATH"));
        return iced::Task::none();
    }

    let mut cmd = std::process::Command::new(prog);
    cmd.args(&args);
    let _ = cmd.spawn();
    state.set_status(format!("Launched {prog}"));
    iced::Task::none()
}

/// Manage the SSH agent.
pub fn manage_agent(state: &mut Shellm, action: AgentAction) -> iced::Task<Message> {
    match action {
        AgentAction::Launch => {
            if state.agent_state.is_active() {
                state.set_status("Agent already running");
                return iced::Task::none();
            }
            let configs = state.configs.clone();
            state.busy = true;
            iced::Task::perform(
                async move {
                    let r = crate::agent::launch_agent(&configs).map_err(|e| e.to_string());
                    Message::AgentLaunched(r)
                },
                |m| m,
            )
        }
        AgentAction::Kill => {
            if state.agent_state == crate::agent::AgentState::External {
                state.set_status("Cannot kill external agent");
                return iced::Task::none();
            }
            if !state.agent_state.is_active() {
                state.set_status("No agent to kill");
                return iced::Task::none();
            }
            let configs = state.configs.clone();
            iced::Task::perform(
                async move {
                    let _ = crate::agent::kill_agent(&configs);
                    Message::AgentKilled
                },
                |m| m,
            )
        }
        AgentAction::Info => {
            let mut text = String::new();
            text.push_str(&format!(
                "SSH_AUTH_SOCK: {}\n",
                state.agent_info.auth_sock.clone().unwrap_or_else(|| "(not set)".into())
            ));
            text.push_str(&format!(
                "SSH_AGENT_PID: {}\n\n",
                state.agent_info.agent_pid.clone().unwrap_or_else(|| "(not set)".into())
            ));
            text.push_str(&crate::agent::list_identities());
            state.agent_info_dialog.text = text;
            state.agent_info_dialog.visible = true;
            iced::Task::none()
        }
        AgentAction::AddIdentity => {
            // Open a file picker. The result is routed via FilePicked.
            iced::Task::perform(
                crate::util::pick_file_async(),
                move |p| Message::FilePicked(FilePickPurpose::AddIdentity, p),
            )
        }
        AgentAction::RemoveIdentity(idx) => {
            let Some(id) = state.identities.get(idx).cloned() else {
                return iced::Task::none();
            };
            let configs = state.configs.clone();
            let path = PathBuf::from(&id);
            iced::Task::perform(
                async move {
                    let r = crate::agent::remove_identity(&configs, &path).map_err(|e| e.to_string());
                    Message::IdentityRemoved(r)
                },
                |m| m,
            )
        }
        AgentAction::SetDefIdent => {
            iced::Task::perform(
                crate::util::pick_file_async(),
                move |p| Message::FilePicked(FilePickPurpose::SetDefIdent, p),
            )
        }
        AgentAction::RmDefIdent => {
            state.configs.defident = None;
            let _ = state.configs.save();
            state.set_status("Default identity removed");
            iced::Task::none()
        }
    }
}
