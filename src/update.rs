//! Update logic — handles every `Message` and updates state accordingly.

use std::path::PathBuf;

use crate::data::history::{append, HistoryEntry, HistCategory};
use crate::message::{ConfigBin, ConfirmKind, ForwardKind, Message};
use crate::state::Shellm;

/// Run a background task on the tokio runtime. We use a simple
/// `tokio::spawn` for fire-and-forget operations and channels for results.
pub fn update(state: &mut Shellm, msg: Message) -> iced::Task<Message> {
    match msg {
        Message::None => iced::Task::none(),

        // ---- Tab / window control ----
        Message::SwitchTab(tab) => {
            state.active_tab = tab;
            state.satellite_mode = false;
            iced::Task::none()
        }
        Message::ToggleSatellite => {
            state.satellite_mode = !state.satellite_mode;
            iced::Task::none()
        }
        Message::Exit => {
            // Mirror do_exit: cleanup runfiles, kill agent (only if ours),
            // save configs, optionally encrypt with GPG, exit.
            crate::ssh::cleanup_runfiles();
            if state.agent_state == crate::agent::AgentState::Ours {
                let _ = crate::agent::kill_agent(&state.configs);
            }
            let _ = state.configs.save();
            // If data protection is on and a passphrase is set, encrypt
            // before exiting.
            if state.configs.protectdata && !state.protect_data_dialog.passphrase.is_empty() {
                let passphrase = state.protect_data_dialog.passphrase.clone();
                let _ = crate::data::protection::encrypt(&passphrase);
            }
            // Trigger window close via iced::window::close (iced 0.13 API).
            // `get_latest()` returns a Task that yields Option<Id>; if Some,
            // we close that window.
            iced::window::get_latest().then(move |opt_id| {
                match opt_id {
                    Some(id) => iced::window::close(id),
                    None => iced::Task::none(),
                }
            })
        }

        // ---- Connections page ----
        Message::ConnectionSelected(idx) => {
            state.selected_connections.clear();
            state.selected_connections.push(idx);
            iced::Task::none()
        }
        Message::ConnectionActivated(_idx) => {
            // Double-click → connect
            crate::update_actions::connect_selected(state)
        }
        Message::ConnectionRightClick(_idx) => {
            // Context menu — for now, just select.
            iced::Task::none()
        }
        Message::ConnectSelected => {
            crate::update_actions::connect_selected(state)
        }
        Message::ConnectScpSelected => {
            crate::update_actions::connect_scp(state)
        }
        Message::LaunchExternalSftp => {
            crate::update_actions::launch_external_sftp(state)
        }
        Message::MultiConnect(mode) => {
            crate::update_actions::multi_connect(state, mode)
        }
        Message::NewConnection => {
            state.new_profile();
            state.set_status("New profile");
            iced::Task::none()
        }
        Message::EditSelectedConnection => {
            if let Some(&idx) = state.selected_connections.first() {
                if let Some(name) = state.connection_name_at(idx).cloned() {
                    state.load_profile_into_editor(&name);
                }
            }
            iced::Task::none()
        }
        Message::DeleteSelectedConnection => {
            if let Some(&idx) = state.selected_connections.first() {
                if let Some(name) = state.connection_name_at(idx).cloned() {
                    let p = state.profiles.get(&name).cloned();
                    state.confirm_dialog = crate::state::ConfirmDialogState {
                        kind: ConfirmKind::DeleteConnection,
                        text: format!("Really delete connection '{}'?", p.map(|p| p.title).unwrap_or_default()),
                        visible: true,
                    };
                }
            }
            iced::Task::none()
        }

        // ---- Profiles page ----
        Message::ProfileSelected(idx) => {
            if let Some(name) = state.connection_name_at(idx).cloned() {
                state.load_profile_into_editor(&name);
            }
            iced::Task::none()
        }
        Message::ProfileNameChanged(s) => {
            state.editing_profile_name = s;
            iced::Task::none()
        }
        Message::ProfileTitleChanged(s) => {
            state.editing_profile.title = s;
            iced::Task::none()
        }
        Message::ProfileHostChanged(s) => {
            state.editing_profile.host = s;
            iced::Task::none()
        }
        Message::ProfileUserChanged(s) => {
            state.editing_profile.user = s;
            iced::Task::none()
        }
        Message::ProfileAskUserToggled(v) => {
            state.editing_profile.askuserspec = v;
            iced::Task::none()
        }
        Message::ProfilePortChanged(s) => {
            if let Ok(p) = s.parse::<u16>() {
                state.editing_profile.port = p;
            } else if s.is_empty() {
                state.editing_profile.port = 22;
            }
            iced::Task::none()
        }
        Message::ProfileCommandChanged(s) => {
            state.editing_profile.command = s;
            iced::Task::none()
        }
        Message::ProfileNoExecToggled(v) => {
            state.editing_profile.noexec = v;
            iced::Task::none()
        }
        Message::ProfileSubsysChanged(s) => {
            state.editing_profile.subsys = s;
            iced::Task::none()
        }
        Message::ProfileIdentityChanged(s) => {
            state.editing_profile.identity = PathBuf::from(s);
            iced::Task::none()
        }
        Message::BrowseIdentity => {
            // Use a native file picker if available; for now we don't have
            // one wired in iced 0.13. We could shell out to zenity/kdialog.
            iced::Task::perform(crate::util::pick_file_async(), move |p| {
                if let Some(p) = p {
                    Message::ProfileIdentityChanged(p.to_string_lossy().into_owned())
                } else {
                    Message::None
                }
            })
        }
        Message::ProfileCfgfileChanged(s) => {
            state.editing_profile.cfgfile = PathBuf::from(s);
            iced::Task::none()
        }
        Message::BrowseCfgfile => {
            iced::Task::perform(crate::util::pick_file_async(), move |p| {
                if let Some(p) = p {
                    Message::ProfileCfgfileChanged(p.to_string_lossy().into_owned())
                } else {
                    Message::None
                }
            })
        }
        Message::ProfileAlgoChanged(s) => {
            if let Some(a) = crate::data::profile::Algo::from_str(&s) {
                state.editing_profile.algo = a;
            }
            iced::Task::none()
        }
        Message::ProfileCompressToggled(v) => {
            state.editing_profile.compress = v;
            iced::Task::none()
        }
        Message::ProfileCompressValChanged(v) => {
            state.editing_profile.compressval = v;
            iced::Task::none()
        }
        Message::ProfileCheckboxChanged(which, v) => {
            state.set_profile_checkbox(which, v);
            iced::Task::none()
        }
        Message::ProfileSshVerChanged(v) => {
            state.editing_profile.sshverconnect = if v == 1 {
                crate::data::SshVer::V1
            } else {
                crate::data::SshVer::V2
            };
            iced::Task::none()
        }
        Message::ProfileIpVerChanged(v) => {
            state.editing_profile.ipverconnect = if v == 6 {
                crate::data::IpVer::V6
            } else {
                crate::data::IpVer::V4
            };
            iced::Task::none()
        }
        Message::ProfileGatewayToggled(v) => {
            state.editing_profile.gateway = v;
            iced::Task::none()
        }
        Message::SaveProfile => {
            match state.save_editing_profile() {
                Ok(name) => {
                    state.set_status(format!("Profile '{name}' saved"));
                    let _ = crate::data::history::append(&crate::data::history::HistoryEntry::new(
                        HistCategory::SshConnect,
                        format!("Saved profile {name}"),
                    ));
                }
                Err(e) => {
                    state.message_dialog = crate::state::MessageDialogState {
                        text: format!("Could not save profile: {e}"),
                        visible: true,
                    };
                }
            }
            iced::Task::none()
        }
        Message::DeleteProfile => {
            let title = state.editing_profile.title.clone();
            state.confirm_dialog = crate::state::ConfirmDialogState {
                kind: ConfirmKind::DeleteProfile,
                text: format!("Really delete profile '{}'?", title),
                visible: true,
            };
            iced::Task::none()
        }
        Message::LoadProfile => {
            // The Profile listbox already drives this via ProfileSelected.
            iced::Task::none()
        }
        Message::NewProfile => {
            state.new_profile();
            iced::Task::none()
        }

        // ---- Forwards dialogs ----
        Message::OpenLocalForwards => {
            let entries = state
                .editing_profile
                .lfs
                .iter()
                .map(|f| (f.listen_port.to_string(), f.host.clone(), f.target_port.to_string(), f.comment.clone()))
                .collect::<Vec<_>>();
            state.forwards_dialog = crate::state::ForwardsDialogState {
                kind: ForwardKind::Local,
                entries,
                selected: None,
                ..Default::default()
            };
            state.forwards_dialog_visible = true;
            iced::Task::none()
        }
        Message::OpenRemoteForwards => {
            let entries = state
                .editing_profile
                .rfs
                .iter()
                .map(|f| (f.listen_port.to_string(), f.host.clone(), f.target_port.to_string(), f.comment.clone()))
                .collect::<Vec<_>>();
            state.forwards_dialog = crate::state::ForwardsDialogState {
                kind: ForwardKind::Remote,
                entries,
                selected: None,
                ..Default::default()
            };
            state.forwards_dialog_visible = true;
            iced::Task::none()
        }
        Message::AddForward(kind, in_port, host, out_port, comment) => {
            let dialog = &mut state.forwards_dialog;
            dialog.entries.push((in_port, host, out_port, comment));
            // Also commit immediately into the profile so the editor state
            // stays consistent.
            commit_forwards(state, kind);
            iced::Task::none()
        }
        Message::DelForward(kind, idx) => {
            if idx < state.forwards_dialog.entries.len() {
                state.forwards_dialog.entries.remove(idx);
                state.forwards_dialog.selected = None;
                commit_forwards(state, kind);
            }
            iced::Task::none()
        }
        Message::ForwardSelected(_kind, idx) => {
            state.forwards_dialog.selected = Some(idx);
            iced::Task::none()
        }
        Message::CloseForwardsDialog => {
            // Commit to the profile.
            let kind = state.forwards_dialog.kind;
            commit_forwards(state, kind);
            state.forwards_dialog = crate::state::ForwardsDialogState::default();
            state.forwards_dialog_visible = false;
            iced::Task::none()
        }
        Message::InsertProtoPort(p) => {
            state.forwards_dialog.new_out_port = p;
            iced::Task::none()
        }

        // ---- Keys / Agent page ----
        Message::OpenKeygenDialog => {
            state.keygen_dialog.keys_list = crate::keygen::list_public_keys();
            state.keygen_dialog_visible = true;
            iced::Task::none()
        }
        Message::OpenHostkeysDialog => {
            state.hostkeys_dialog.entries = crate::keygen::read_known_hosts();
            state.hostkeys_dialog.visible = true;
            iced::Task::none()
        }
        Message::OpenKeydistWizard => {
            state.key_dist_wizard = crate::state::KeyDistWizardState {
                visible: true,
                step: 1,
                selected_key: String::new(),
                selected_targets: Vec::new(),
                message: "Select a public key to distribute.".into(),
            };
            state.keygen_dialog.keys_list = crate::keygen::list_public_keys();
            iced::Task::none()
        }
        Message::ManageAgent(action) => {
            crate::update_actions::manage_agent(state, action)
        }

        // ---- Configs page ----
        Message::ConfigBinChanged(which, val) => {
            match which {
                ConfigBin::Ssh => state.configs.sshbin = val,
                ConfigBin::Keygen => state.configs.keygenbin = val,
                ConfigBin::Agent => state.configs.agentbin = val,
                ConfigBin::Add => state.configs.addbin = val,
                ConfigBin::Askpass => state.configs.askpassbin = val,
                ConfigBin::Scp => state.configs.scpbin = val,
                ConfigBin::Browser => state.configs.browserbin = val,
            }
            iced::Task::none()
        }
        Message::BrowseConfigBin(which) => {
            iced::Task::perform(crate::util::pick_file_async(), move |p| {
                if let Some(p) = p {
                    Message::ConfigBinChanged(which, p.to_string_lossy().into_owned())
                } else {
                    Message::None
                }
            })
        }
        Message::ConfigTerminalChanged(t) => {
            state.configs.termver = t;
            iced::Task::none()
        }
        Message::ConfigSftpChanged(s) => {
            state.configs.sftpbin = s;
            iced::Task::none()
        }
        Message::ConfigScpBackendChanged(b) => {
            state.configs.scp_backend = b;
            iced::Task::none()
        }
        Message::ConfigBrowserChanged(s) => {
            state.configs.browserbin = s;
            iced::Task::none()
        }
        Message::SaveConfigs => {
            match state.configs.save() {
                Ok(_) => state.set_status("Global configs saved"),
                Err(e) => state.set_status(format!("Config save failed: {e}")),
            }
            iced::Task::none()
        }

        // ---- Dialogs ----
        Message::AskUserOk(s) => {
            state.ask_user.value = s;
            state.ask_user.kind = crate::state::AskUserKind::default();
            iced::Task::none()
        }
        Message::AskUserCancel => {
            state.ask_user.value = "#####".into();
            state.ask_user.kind = crate::state::AskUserKind::default();
            iced::Task::none()
        }
        Message::Confirm(kind, yes) => {
            state.confirm_dialog.visible = false;
            if yes {
                match kind {
                    ConfirmKind::DeleteConnection | ConfirmKind::DeleteProfile => {
                        if let Err(e) = state.delete_editing_profile() {
                            state.message_dialog = crate::state::MessageDialogState {
                                text: format!("Delete failed: {e}"),
                                visible: true,
                            };
                        } else {
                            state.set_status("Profile deleted");
                        }
                    }
                    ConfirmKind::DeleteKey => {
                        // Handled via dedicated action.
                    }
                    ConfirmKind::DeleteHostkey => {}
                    ConfirmKind::OverwriteKey => {}
                    ConfirmKind::Exit => {
                        return iced::Task::perform(async {}, |_| Message::Exit);
                    }
                    ConfirmKind::Generic => {}
                }
            }
            iced::Task::none()
        }
        Message::ShowMessage(text) => {
            state.message_dialog = crate::state::MessageDialogState {
                text,
                visible: true,
            };
            iced::Task::none()
        }
        Message::CloseMessage => {
            state.message_dialog.visible = false;
            iced::Task::none()
        }
        Message::OpenAbout => {
            state.about_dialog.visible = true;
            iced::Task::none()
        }
        Message::CloseAbout => {
            state.about_dialog.visible = false;
            iced::Task::none()
        }
        Message::OpenHistory => {
            state.history_dialog.entries = crate::data::history::read_all();
            state.history_dialog.visible = true;
            iced::Task::none()
        }
        Message::CloseHistory => {
            state.history_dialog.visible = false;
            iced::Task::none()
        }
        Message::OpenTrace => {
            state.trace_dialog.text = crate::data::history::read_trace();
            state.trace_dialog.visible = true;
            iced::Task::none()
        }
        Message::CloseTrace => {
            state.trace_dialog.visible = false;
            iced::Task::none()
        }
        Message::OpenColors => {
            let c = &state.configs;
            state.colors_dialog = crate::state::ColorsDialogState {
                visible: true,
                fore: c.fore.clone().unwrap_or_default(),
                back: c.back.clone().unwrap_or_default(),
                entfore: c.entfore.clone().unwrap_or_default(),
                entback: c.entback.clone(),
                listfore: c.listfore.clone().unwrap_or_default(),
                listback: c.listback.clone(),
                fore_default: c.fore.is_none(),
                back_default: c.back.is_none(),
                entfore_default: c.entfore.is_none(),
                entback_default: false,
                listfore_default: c.listfore.is_none(),
                listback_default: false,
            };
            iced::Task::none()
        }
        Message::CloseColors => {
            state.colors_dialog.visible = false;
            iced::Task::none()
        }
        Message::OpenFonts => {
            // Delegate to the FontsShow handler.
            let msg = Message::FontsShow;
            return update(state, msg);
        }
        Message::CloseFonts => iced::Task::none(),
        Message::ShowAgentInfo => {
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
        Message::CloseAgentInfo => {
            state.agent_info_dialog.visible = false;
            iced::Task::none()
        }
        Message::OpenKeyInfo(path) => {
            iced::Task::perform(
                async move {
                    let r = crate::keygen::key_info(&path).map_err(|e| e.to_string());
                    Message::KeyInfoLoaded(r)
                },
                |m| m,
            )
        }
        Message::CloseKeyInfo => {
            state.key_info_dialog.visible = false;
            iced::Task::none()
        }

        // ---- Key generation dialog ----
        Message::KeygenCommentChanged(s) => {
            state.keygen_dialog.comment = s;
            iced::Task::none()
        }
        Message::KeygenFileChanged(s) => {
            state.keygen_dialog.file = s;
            iced::Task::none()
        }
        Message::KeygenBrowseFile => {
            iced::Task::perform(crate::util::pick_file_async(), move |p| {
                if let Some(p) = p {
                    Message::KeygenFileChanged(p.to_string_lossy().into_owned())
                } else {
                    Message::None
                }
            })
        }
        Message::KeygenPassChanged(s) => {
            state.keygen_dialog.pass1 = s;
            iced::Task::none()
        }
        Message::KeygenPass2Changed(s) => {
            state.keygen_dialog.pass2 = s;
            iced::Task::none()
        }
        Message::KeygenNoPassToggled(v) => {
            state.keygen_dialog.no_pass = v;
            iced::Task::none()
        }
        Message::KeygenTypeChanged(t) => {
            state.keygen_dialog.key_type = t;
            iced::Task::none()
        }
        Message::KeygenGenerate => {
            let k = state.keygen_dialog.clone();
            let configs = state.configs.clone();
            // Validate inputs.
            if k.file.is_empty() {
                state.message_dialog = crate::state::MessageDialogState {
                    text: "Please enter the file name for the new key!".into(),
                    visible: true,
                };
                return iced::Task::none();
            }
            let path = PathBuf::from(&k.file);
            if path.exists() {
                state.confirm_dialog = crate::state::ConfirmDialogState {
                    kind: ConfirmKind::OverwriteKey,
                    text: format!("{} exists. Overwrite?", path.display()),
                    visible: true,
                };
                return iced::Task::none();
            }
            let pass = if k.no_pass {
                String::new()
            } else if k.pass1 != k.pass2 {
                state.message_dialog = crate::state::MessageDialogState {
                    text: "Password and repeated password are not the same!".into(),
                    visible: true,
                };
                return iced::Task::none();
            } else if k.pass1.is_empty() {
                state.message_dialog = crate::state::MessageDialogState {
                    text: "Please enter the password for the new key!".into(),
                    visible: true,
                };
                return iced::Task::none();
            } else {
                k.pass1.clone()
            };
            iced::Task::perform(
                async move {
                    let r = crate::keygen::generate_keypair(&configs, k.key_type, &path, &pass, &k.comment)
                        .map_err(|e| e.to_string());
                    Message::KeyPairGenerated(r)
                },
                |m| m,
            )
        }
        Message::KeygenClose => {
            state.keygen_dialog_visible = false;
            iced::Task::none()
        }
        Message::KeygenRefreshList => {
            state.keygen_dialog.keys_list = crate::keygen::list_public_keys();
            iced::Task::none()
        }
        Message::KeygenShowInfo(name) => {
            let p = crate::data::paths::ssh_dir().join(format!("{name}.pub"));
            iced::Task::perform(
                async move {
                    let r = crate::keygen::key_info(&p).map_err(|e| e.to_string());
                    Message::KeyInfoLoaded(r)
                },
                |m| m,
            )
        }
        Message::KeygenDeleteKey(name) => {
            state.confirm_dialog = crate::state::ConfirmDialogState {
                kind: ConfirmKind::DeleteKey,
                text: format!("Really delete key '{}'?", name),
                visible: true,
            };
            iced::Task::none()
        }
        Message::KeygenChangePassStart(name) => {
            state.keygen_dialog.change_pass = crate::state::ChangePassState {
                target_key: name,
                visible: true,
                ..Default::default()
            };
            iced::Task::none()
        }
        Message::KeygenChangePassOldChanged(s) => {
            state.keygen_dialog.change_pass.old_pass = s;
            iced::Task::none()
        }
        Message::KeygenChangePassNew1Changed(s) => {
            state.keygen_dialog.change_pass.new_pass1 = s;
            iced::Task::none()
        }
        Message::KeygenChangePassNew2Changed(s) => {
            state.keygen_dialog.change_pass.new_pass2 = s;
            iced::Task::none()
        }
        Message::KeygenChangePassCommentChanged(s) => {
            state.keygen_dialog.change_pass.comment = s;
            iced::Task::none()
        }
        Message::KeygenChangePassDo => {
            let cp = state.keygen_dialog.change_pass.clone();
            let configs = state.configs.clone();
            if cp.new_pass1 != cp.new_pass2 {
                state.message_dialog = crate::state::MessageDialogState {
                    text: "New passwords do not match!".into(),
                    visible: true,
                };
                return iced::Task::none();
            }
            iced::Task::perform(
                async move {
                    let p = crate::data::paths::ssh_dir().join(&cp.target_key);
                    let r = crate::keygen::change_passphrase(&configs, &p, &cp.old_pass, &cp.new_pass1)
                        .map_err(|e| e.to_string());
                    Message::PassphraseChanged(r)
                },
                |m| m,
            )
        }
        Message::KeygenChangePassClose => {
            state.keygen_dialog.change_pass.visible = false;
            iced::Task::none()
        }

        // ---- Hostkeys dialog ----
        Message::HostkeyDelete(host) => {
            let configs = state.configs.clone();
            iced::Task::perform(
                async move {
                    let r = crate::keygen::remove_hostkey(&configs, &host).map_err(|e| e.to_string());
                    Message::HostkeyDeleted(r)
                },
                |m| m,
            )
        }
        Message::HostkeyClose => {
            state.hostkeys_dialog.visible = false;
            iced::Task::none()
        }

        // ---- Background tasks ----
        Message::AgentLaunched(r) => {
            state.busy = false;
            match r {
                Ok(info) => {
                    state.agent_state = crate::agent::AgentState::Ours;
                    state.agent_info = info;
                    state.set_status("Agent active");
                    let _ = crate::data::history::append(&crate::data::history::HistoryEntry::new(
                        HistCategory::Agent,
                        "Agent launched",
                    ));
                }
                Err(e) => {
                    state.set_status(format!("Agent launch failed: {e}"));
                }
            }
            iced::Task::none()
        }
        Message::AgentKilled => {
            state.agent_state = crate::agent::AgentState::None;
            state.agent_info = crate::agent::AgentInfo::default();
            state.identities.clear();
            state.set_status("Agent killed");
            iced::Task::none()
        }
        Message::AgentInfoLoaded(text) => {
            state.agent_info_dialog.text = text;
            state.agent_info_dialog.visible = true;
            iced::Task::none()
        }
        Message::IdentityAdded(r) => {
            match r {
                Ok(_) => {
                    // Reload identities list.
                    let text = crate::agent::list_identities();
                    state.identities = text.lines().map(|s| s.to_string()).collect();
                    state.set_status("Identity added");
                }
                Err(e) => state.set_status(format!("Add identity failed: {e}")),
            }
            iced::Task::none()
        }
        Message::IdentityRemoved(r) => {
            match r {
                Ok(_) => {
                    let text = crate::agent::list_identities();
                    state.identities = text.lines().map(|s| s.to_string()).collect();
                    state.set_status("Identity removed");
                }
                Err(e) => state.set_status(format!("Remove identity failed: {e}")),
            }
            iced::Task::none()
        }
        Message::KeyInfoLoaded(r) => {
            match r {
                Ok(info) => {
                    state.key_info_dialog.fingerprint = info.fingerprint;
                    state.key_info_dialog.bubblebabble = info.bubblebabble;
                    state.key_info_dialog.visible = true;
                }
                Err(e) => {
                    state.message_dialog = crate::state::MessageDialogState {
                        text: format!("Key info failed: {e}"),
                        visible: true,
                    };
                }
            }
            iced::Task::none()
        }
        Message::KeyPairGenerated(r) => {
            match r {
                Ok(_) => {
                    state.set_status("Keypair generated");
                    state.keygen_dialog.keys_list = crate::keygen::list_public_keys();
                    let _ = crate::data::history::append(&crate::data::history::HistoryEntry::new(
                        HistCategory::Keygen,
                        format!("Generated key: {}", state.keygen_dialog.file),
                    ));
                }
                Err(e) => {
                    state.message_dialog = crate::state::MessageDialogState {
                        text: format!("Keygen failed: {e}"),
                        visible: true,
                    };
                }
            }
            iced::Task::none()
        }
        Message::PassphraseChanged(r) => {
            match r {
                Ok(_) => {
                    state.set_status("Passphrase changed");
                    state.keygen_dialog.change_pass.visible = false;
                }
                Err(e) => {
                    state.message_dialog = crate::state::MessageDialogState {
                        text: format!("Passphrase change failed: {e}"),
                        visible: true,
                    };
                }
            }
            iced::Task::none()
        }
        Message::HostkeyDeleted(r) => {
            match r {
                Ok(_) => {
                    state.set_status("Hostkey deleted");
                    state.hostkeys_dialog.entries = crate::keygen::read_known_hosts();
                }
                Err(e) => state.set_status(format!("Delete hostkey failed: {e}")),
            }
            iced::Task::none()
        }
        Message::StatusUpdate(s) => {
            state.set_status(s);
            iced::Task::none()
        }
        Message::ExternalAgentDetected(info) => {
            if let Some(info) = info {
                state.agent_state = crate::agent::AgentState::External;
                state.agent_info = info.clone();
                state.identities = info.identities.clone();
                state.set_status("Accepted external agent");
            }
            iced::Task::none()
        }
        Message::ProfilesRefreshed(_) => {
            state.refresh_profiles();
            iced::Task::none()
        }
        Message::ConfigsSaved => {
            state.set_status("Configs saved");
            iced::Task::none()
        }
        Message::ProfileSaved(name) => {
            state.set_status(format!("Profile {name} saved"));
            state.refresh_profiles();
            iced::Task::none()
        }
        Message::ProfileDeleted => {
            state.set_status("Profile deleted");
            state.refresh_profiles();
            iced::Task::none()
        }
        Message::HistoryLoaded(entries) => {
            state.history_dialog.entries = entries;
            state.history_dialog.visible = true;
            iced::Task::none()
        }
        Message::TraceLoaded(text) => {
            state.trace_dialog.text = text;
            state.trace_dialog.visible = true;
            iced::Task::none()
        }
        Message::LaunchResult(text) => {
            state.set_status(text);
            iced::Task::none()
        }
        Message::ClearStatus => {
            state.status.clear();
            iced::Task::none()
        }

        // ---- File picker (async) ----
        Message::FilePicked(purpose, path) => {
            handle_file_picked(state, purpose, path)
        }

        // ---- Ask-for-user modal ----
        Message::AskUserShow(prompt) => {
            state.ask_user_modal = crate::state::AskUserModalState {
                visible: true,
                prompt,
                value: String::new(),
                pending: None,
            };
            iced::Task::none()
        }
        Message::AskUserInputChanged(s) => {
            state.ask_user_modal.value = s;
            iced::Task::none()
        }
        Message::AskUserSubmit => {
            let value = std::mem::take(&mut state.ask_user_modal.value);
            let pending = state.ask_user_modal.pending.take();
            state.ask_user_modal.visible = false;
            state.ask_user_modal.prompt.clear();
            if value == "#####" {
                // Cancel sentinel.
                state.set_status("Connect cancelled");
                return iced::Task::none();
            }
            if let Some(crate::state::PendingOp::ConnectForProfile { profile_name }) = pending {
                crate::update_actions::connect_for_profile_with_user(state, &profile_name, &value);
            }
            iced::Task::none()
        }
        Message::AskUserCancelRequest => {
            state.ask_user_modal.visible = false;
            state.ask_user_modal.value.clear();
            state.ask_user_modal.pending = None;
            state.set_status("Cancelled");
            iced::Task::none()
        }

        // ---- Key distribution wizard ----
        Message::KeyDistPickKey(name) => {
            state.key_dist_wizard.message = format!("Selected key: {name}. Pick target connections.");
            state.key_dist_wizard.selected_key = name;
            state.key_dist_wizard.step = 2;
            iced::Task::none()
        }
        Message::KeyDistPickTarget(name) => {
            if let Some(idx) = state.key_dist_wizard.selected_targets.iter().position(|n| n == &name) {
                state.key_dist_wizard.selected_targets.remove(idx);
            } else {
                state.key_dist_wizard.selected_targets.push(name);
            }
            iced::Task::none()
        }
        Message::KeyDistNextStep => {
            if state.key_dist_wizard.step < 3 {
                state.key_dist_wizard.step += 1;
            }
            if state.key_dist_wizard.step == 3 {
                let key = &state.key_dist_wizard.selected_key;
                let targets = state.key_dist_wizard.selected_targets.join(", ");
                state.key_dist_wizard.message = format!("Distribute {key} to: {targets}");
            }
            iced::Task::none()
        }
        Message::KeyDistPrevStep => {
            if state.key_dist_wizard.step > 1 {
                state.key_dist_wizard.step -= 1;
            }
            iced::Task::none()
        }
        Message::KeyDistFinish => {
            finish_key_distribution(state);
            state.key_dist_wizard.visible = false;
            iced::Task::none()
        }
        Message::KeyDistCancel => {
            state.key_dist_wizard.visible = false;
            state.key_dist_wizard.step = 1;
            state.key_dist_wizard.selected_key.clear();
            state.key_dist_wizard.selected_targets.clear();
            state.key_dist_wizard.message.clear();
            iced::Task::none()
        }

        // ---- Colors dialog ----
        Message::ColorsFieldChanged(field, val) => {
            match field {
                crate::message::ColorsField::Fore => state.colors_dialog.fore = val,
                crate::message::ColorsField::Back => state.colors_dialog.back = val,
                crate::message::ColorsField::EntFore => state.colors_dialog.entfore = val,
                crate::message::ColorsField::EntBack => state.colors_dialog.entback = val,
                crate::message::ColorsField::ListFore => state.colors_dialog.listfore = val,
                crate::message::ColorsField::ListBack => state.colors_dialog.listback = val,
            }
            iced::Task::none()
        }
        Message::ColorsDefaultToggled(field, default) => {
            match field {
                crate::message::ColorsField::Fore => state.colors_dialog.fore_default = default,
                crate::message::ColorsField::Back => state.colors_dialog.back_default = default,
                crate::message::ColorsField::EntFore => state.colors_dialog.entfore_default = default,
                crate::message::ColorsField::EntBack => state.colors_dialog.entback_default = default,
                crate::message::ColorsField::ListFore => state.colors_dialog.listfore_default = default,
                crate::message::ColorsField::ListBack => state.colors_dialog.listback_default = default,
            }
            iced::Task::none()
        }
        Message::ColorsSave => {
            let d = &state.colors_dialog;
            state.configs.fore = if d.fore_default { None } else { Some(d.fore.clone()) };
            state.configs.back = if d.back_default { None } else { Some(d.back.clone()) };
            state.configs.entfore = if d.entfore_default { None } else { Some(d.entfore.clone()) };
            state.configs.entback = d.entback.clone();
            state.configs.listfore = if d.listfore_default { None } else { Some(d.listfore.clone()) };
            state.configs.listback = d.listback.clone();
            let _ = state.configs.save();
            state.colors_dialog.visible = false;
            state.set_status("Colors saved");
            iced::Task::none()
        }

        // ---- Fonts dialog ----
        Message::FontsShow => {
            let c = &state.configs;
            state.fonts_dialog = crate::state::FontsDialogState {
                visible: true,
                fontfam: c.fontfam.clone().unwrap_or_default(),
                fontsize: c.fontsize.unwrap_or(12),
                bold: c.fontbold,
                italic: c.fontitalic,
                sysfonts: c.sysfonts,
            };
            iced::Task::none()
        }
        Message::FontsFontFamilyChanged(s) => {
            state.fonts_dialog.fontfam = s;
            iced::Task::none()
        }
        Message::FontsSizeChanged(n) => {
            state.fonts_dialog.fontsize = n;
            iced::Task::none()
        }
        Message::FontsBoldToggled(b) => {
            state.fonts_dialog.bold = b;
            iced::Task::none()
        }
        Message::FontsItalicToggled(b) => {
            state.fonts_dialog.italic = b;
            iced::Task::none()
        }
        Message::FontsSystemToggled(b) => {
            state.fonts_dialog.sysfonts = b;
            iced::Task::none()
        }
        Message::FontsSave => {
            let d = &state.fonts_dialog;
            state.configs.fontfam = if d.fontfam.is_empty() { None } else { Some(d.fontfam.clone()) };
            state.configs.fontsize = Some(d.fontsize);
            state.configs.fontbold = d.bold;
            state.configs.fontitalic = d.italic;
            state.configs.sysfonts = d.sysfonts;
            let _ = state.configs.save();
            state.fonts_dialog.visible = false;
            state.set_status("Fonts saved");
            iced::Task::none()
        }
        Message::FontsClose => {
            state.fonts_dialog.visible = false;
            iced::Task::none()
        }

        // ---- Profile export ----
        Message::ExportProfileShow => {
            if state.editing_profile.host.is_empty() {
                state.message_dialog = crate::state::MessageDialogState {
                    text: "Load a profile first (Profiles tab → pick from list)".into(),
                    visible: true,
                };
                return iced::Task::none();
            }
            state.export_dialog = crate::state::ExportDialogState {
                visible: true,
                format: crate::message::ExportFormat::ShellScript,
                result_message: String::new(),
            };
            iced::Task::none()
        }
        Message::ExportProfileFormatChanged(f) => {
            state.export_dialog.format = f;
            iced::Task::none()
        }
        Message::ExportProfileDo => {
            let p = state.editing_profile.clone();
            let configs = state.configs.clone();
            let format = state.export_dialog.format;
            let text = crate::profiles_export::export_profile(&p, &configs, format);
            state.export_dialog.result_message = text;
            iced::Task::none()
        }
        Message::ExportProfileClose => {
            state.export_dialog.visible = false;
            state.export_dialog.result_message.clear();
            iced::Task::none()
        }
        Message::ExportProfileResult(_) => iced::Task::none(),

        // ---- Remote account manager ----
        Message::RemoteAcctOpen => {
            // Open for the first selected profile.
            let Some(name) = state.selected_connections.first()
                .and_then(|&i| state.connection_name_at(i).cloned())
                .or_else(|| state.profile_order.first().cloned())
            else {
                state.message_dialog = crate::state::MessageDialogState {
                    text: "No profile selected".into(),
                    visible: true,
                };
                return iced::Task::none();
            };
            let Some(p) = state.profiles.get(&name).cloned() else {
                return iced::Task::none();
            };
            state.remote_acct_dialog = crate::state::RemoteAcctDialogState {
                visible: true,
                target_profile: name.clone(),
                host: p.host.clone(),
                port: p.port,
                user: p.user.clone(),
                shosts: String::new(),
                auth_keys: String::new(),
                status: "Reading remote files...".into(),
            };
            let host = p.host.clone();
            let port = p.port;
            let user = p.user.clone();
            let scpbin = state.configs.scpbin.clone();
            iced::Task::perform(
                async move {
                    let r = read_remote_acct(&host, port, &user, &scpbin);
                    Message::RemoteAcctReadResult(r)
                },
                |m| m,
            )
        }
        Message::RemoteAcctShostsChanged(s) => {
            state.remote_acct_dialog.shosts = s;
            iced::Task::none()
        }
        Message::RemoteAcctAuthKeysChanged(s) => {
            state.remote_acct_dialog.auth_keys = s;
            iced::Task::none()
        }
        Message::RemoteAcctWrite => {
            let d = state.remote_acct_dialog.clone();
            let scpbin = state.configs.scpbin.clone();
            iced::Task::perform(
                async move {
                    let r = write_remote_acct(&d.host, d.port, &d.user, &scpbin, &d.shosts, &d.auth_keys);
                    Message::RemoteAcctWriteResult(r)
                },
                |m| m,
            )
        }
        Message::RemoteAcctCancel => {
            state.remote_acct_dialog.visible = false;
            iced::Task::none()
        }
        Message::RemoteAcctReadResult(r) => {
            match r {
                Ok((shosts, auth_keys)) => {
                    state.remote_acct_dialog.shosts = shosts;
                    state.remote_acct_dialog.auth_keys = auth_keys;
                    state.remote_acct_dialog.status = "Remote files loaded — edit and Write to push back.".into();
                }
                Err(e) => {
                    state.remote_acct_dialog.status = format!("Read failed: {e}");
                }
            }
            iced::Task::none()
        }
        Message::RemoteAcctWriteResult(r) => {
            match r {
                Ok(_) => state.remote_acct_dialog.status = "Remote configuration written.".into(),
                Err(e) => state.remote_acct_dialog.status = format!("Write failed: {e}"),
            }
            iced::Task::none()
        }

        // ---- GPG data protection ----
        Message::ProtectDataToggle(v) => {
            state.configs.protectdata = v;
            let _ = state.configs.save();
            if v {
                state.protect_data_dialog.visible = true;
                state.protect_data_dialog.status = "Enter passphrase to encrypt ~/.shellm/ on exit".into();
            } else {
                state.set_status("Data protection disabled");
            }
            iced::Task::none()
        }
        Message::ProtectDataPassphraseShow => {
            state.protect_data_dialog.visible = true;
            iced::Task::none()
        }
        Message::ProtectDataPassphraseChanged(s) => {
            state.protect_data_dialog.passphrase = s;
            iced::Task::none()
        }
        Message::ProtectDataEncrypt => {
            let passphrase = state.protect_data_dialog.passphrase.clone();
            state.protect_data_dialog.status = "Encrypting...".into();
            iced::Task::perform(
                async move {
                    let r = crate::data::protection::encrypt(&passphrase);
                    Message::ProtectDataResult(r.map_err(|e| e.to_string()))
                },
                |m| m,
            )
        }
        Message::ProtectDataDecrypt => {
            let passphrase = state.protect_data_dialog.passphrase.clone();
            state.protect_data_dialog.status = "Decrypting...".into();
            iced::Task::perform(
                async move {
                    let r = crate::data::protection::decrypt(&passphrase);
                    Message::ProtectDataResult(r.map_err(|e| e.to_string()))
                },
                |m| m,
            )
        }
        Message::ProtectDataResult(r) => {
            match r {
                Ok(_) => {
                    state.protect_data_dialog.visible = false;
                    state.set_status("Data protection operation completed");
                }
                Err(e) => {
                    state.protect_data_dialog.status = format!("Error: {e}");
                }
            }
            iced::Task::none()
        }

        // ---- Launcher checkbox (configs) ----
        Message::LauncherToggled(v) => {
            state.configs.launcher = v;
            let _ = state.configs.save();
            state.set_status(if v { "Agent will launch at startup" } else { "Agent won't auto-launch" });
            iced::Task::none()
        }

        // ---- Context menu ----
        Message::ContextMenuShow(idx) => {
            state.context_menu.visible = true;
            state.context_menu.connection_idx = idx;
            state.selected_connections = vec![idx];
            iced::Task::none()
        }
        Message::ContextMenuClose => {
            state.context_menu.visible = false;
            iced::Task::none()
        }

        // ---- SCP browser ----
        Message::ScpConnect(profile_name) => {
            let Some(p) = state.profiles.get(&profile_name).cloned() else {
                state.scp_browser.status = format!("Profile '{profile_name}' not found");
                return iced::Task::none();
            };
            let user = if p.user.is_empty() {
                std::env::var("USER").unwrap_or_default()
            } else {
                p.user.clone()
            };
            state.scp_browser.connected_profile = Some(profile_name.clone());
            state.scp_browser.connected_host = p.host.clone();
            state.scp_browser.connected_port = p.port;
            state.scp_browser.connected_user = user;
            state.scp_browser.remote_cwd = "~".to_string();
            state.scp_browser.remote_path_input = "~".to_string();
            state.scp_browser.status = format!("Connecting to {}@{}:{}...", p.user, p.host, p.port);
            state.scp_browser.busy = true;
            // Refresh both listings.
            let local_path = state.scp_browser.local_cwd.clone();
            let host = state.scp_browser.connected_host.clone();
            let port = state.scp_browser.connected_port;
            let user_clone = state.scp_browser.connected_user.clone();
            let backend = state.configs.scp_backend;
            let sshbin = state.configs.sshbin.clone();
            iced::Task::batch([
                iced::Task::perform(
                    async move {
                        let r = crate::scp_browser::list_local(&local_path);
                        Message::ScpLocalListingLoaded(r)
                    },
                    |m| m,
                ),
                iced::Task::perform(
                    async move {
                        let r = crate::scp_browser::list_remote(backend, &sshbin, &host, port, &user_clone, "~");
                        Message::ScpRemoteListingLoaded(r)
                    },
                    |m| m,
                ),
            ])
        }
        Message::ScpDisconnect => {
            state.scp_browser.connected_profile = None;
            state.scp_browser.connected_host.clear();
            state.scp_browser.connected_port = 22;
            state.scp_browser.connected_user.clear();
            state.scp_browser.remote_cwd.clear();
            state.scp_browser.remote_entries.clear();
            state.scp_browser.remote_selected = None;
            state.scp_browser.remote_path_input.clear();
            state.scp_browser.status = "Disconnected.".into();
            iced::Task::none()
        }
        Message::ScpLocalRefresh => {
            let path = state.scp_browser.local_cwd.clone();
            state.scp_browser.busy = true;
            state.scp_browser.status = "Refreshing local...".into();
            iced::Task::perform(
                async move {
                    let r = crate::scp_browser::list_local(&path);
                    Message::ScpLocalListingLoaded(r)
                },
                |m| m,
            )
        }
        Message::ScpRemoteRefresh => {
            if state.scp_browser.connected_profile.is_none() {
                state.scp_browser.status = "Not connected.".into();
                return iced::Task::none();
            }
            let host = state.scp_browser.connected_host.clone();
            let port = state.scp_browser.connected_port;
            let user = state.scp_browser.connected_user.clone();
            let path = state.scp_browser.remote_cwd.clone();
            let backend = state.configs.scp_backend;
            let sshbin = state.configs.sshbin.clone();
            state.scp_browser.busy = true;
            state.scp_browser.status = "Refreshing remote...".into();
            iced::Task::perform(
                async move {
                    let r = crate::scp_browser::list_remote(backend, &sshbin, &host, port, &user, &path);
                    Message::ScpRemoteListingLoaded(r)
                },
                |m| m,
            )
        }
        Message::ScpLocalSelect(idx) => {
            state.scp_browser.local_selected = Some(idx);
            iced::Task::none()
        }
        Message::ScpRemoteSelect(idx) => {
            state.scp_browser.remote_selected = Some(idx);
            iced::Task::none()
        }
        Message::ScpLocalActivate(idx) => {
            // Single-click activate: select, then open if dir.
            let Some(entry) = state.scp_browser.local_entries.get(idx).cloned() else {
                return iced::Task::none();
            };
            state.scp_browser.local_selected = Some(idx);
            if entry.is_dir {
                let new_path = crate::scp_browser::join_local(&state.scp_browser.local_cwd, &entry.name);
                state.scp_browser.local_cwd = new_path.clone();
                state.scp_browser.local_path_input = new_path.to_string_lossy().into_owned();
                state.scp_browser.local_selected = None;
                return update(state, Message::ScpLocalRefresh);
            }
            iced::Task::none()
        }
        Message::ScpRemoteActivate(idx) => {
            let Some(entry) = state.scp_browser.remote_entries.get(idx).cloned() else {
                return iced::Task::none();
            };
            state.scp_browser.remote_selected = Some(idx);
            if entry.is_dir {
                let new_path = crate::scp_browser::join_remote(&state.scp_browser.remote_cwd, &entry.name);
                state.scp_browser.remote_cwd = new_path.clone();
                state.scp_browser.remote_path_input = new_path;
                state.scp_browser.remote_selected = None;
                return update(state, Message::ScpRemoteRefresh);
            }
            iced::Task::none()
        }
        Message::ScpLocalUp => {
            let parent = state.scp_browser.local_cwd.parent().map(|p| p.to_path_buf());
            if let Some(p) = parent {
                state.scp_browser.local_cwd = p.clone();
                state.scp_browser.local_path_input = p.to_string_lossy().into_owned();
                state.scp_browser.local_selected = None;
                return update(state, Message::ScpLocalRefresh);
            }
            iced::Task::none()
        }
        Message::ScpRemoteUp => {
            let new_path = crate::scp_browser::join_remote(&state.scp_browser.remote_cwd, "..");
            state.scp_browser.remote_cwd = new_path.clone();
            state.scp_browser.remote_path_input = new_path;
            state.scp_browser.remote_selected = None;
            update(state, Message::ScpRemoteRefresh)
        }
        Message::ScpLocalPathInputChanged(s) => {
            state.scp_browser.local_path_input = s;
            iced::Task::none()
        }
        Message::ScpRemotePathInputChanged(s) => {
            state.scp_browser.remote_path_input = s;
            iced::Task::none()
        }
        Message::ScpLocalGoTo => {
            let p = std::path::PathBuf::from(&state.scp_browser.local_path_input);
            if p.is_dir() {
                state.scp_browser.local_cwd = p;
                state.scp_browser.local_selected = None;
                return update(state, Message::ScpLocalRefresh);
            } else {
                state.scp_browser.status = format!("Not a directory: {}", p.display());
            }
            iced::Task::none()
        }
        Message::ScpRemoteGoTo => {
            let p = state.scp_browser.remote_path_input.clone();
            state.scp_browser.remote_cwd = p;
            state.scp_browser.remote_selected = None;
            update(state, Message::ScpRemoteRefresh)
        }
        Message::ScpUpload => {
            let Some(idx) = state.scp_browser.local_selected else { return iced::Task::none(); };
            let Some(entry) = state.scp_browser.local_entries.get(idx).cloned() else { return iced::Task::none(); };
            if entry.is_parent() {
                state.scp_browser.status = "Cannot upload '..'.".into();
                return iced::Task::none();
            }
            let local_path = crate::scp_browser::join_local(&state.scp_browser.local_cwd, &entry.name);
            let remote_path = if state.scp_browser.remote_cwd.is_empty() || state.scp_browser.remote_cwd == "~" {
                entry.name.clone()
            } else {
                crate::scp_browser::join_remote(&state.scp_browser.remote_cwd, &entry.name)
            };
            let scpbin = state.configs.scpbin.clone();
            let host = state.scp_browser.connected_host.clone();
            let port = state.scp_browser.connected_port;
            let user = state.scp_browser.connected_user.clone();
            state.scp_browser.busy = true;
            state.scp_browser.status = format!("Uploading {} → {}:{}...", entry.name, host, remote_path);
            iced::Task::perform(
                async move {
                    let r = crate::scp_browser::upload(&scpbin, &host, port, &user, &local_path, &remote_path);
                    Message::ScpOpCompleted(r.map(|_| crate::scp_browser::ScpOp::Upload))
                },
                |m| m,
            )
        }
        Message::ScpDownload => {
            let Some(idx) = state.scp_browser.remote_selected else { return iced::Task::none(); };
            let Some(entry) = state.scp_browser.remote_entries.get(idx).cloned() else { return iced::Task::none(); };
            if entry.is_parent() {
                state.scp_browser.status = "Cannot download '..'.".into();
                return iced::Task::none();
            }
            let remote_path = if state.scp_browser.remote_cwd.is_empty() || state.scp_browser.remote_cwd == "~" {
                entry.name.clone()
            } else {
                crate::scp_browser::join_remote(&state.scp_browser.remote_cwd, &entry.name)
            };
            let local_path = crate::scp_browser::join_local(&state.scp_browser.local_cwd, &entry.name);
            let scpbin = state.configs.scpbin.clone();
            let host = state.scp_browser.connected_host.clone();
            let port = state.scp_browser.connected_port;
            let user = state.scp_browser.connected_user.clone();
            state.scp_browser.busy = true;
            state.scp_browser.status = format!("Downloading {}:{} → {}", host, remote_path, local_path.display());
            iced::Task::perform(
                async move {
                    let r = crate::scp_browser::download(&scpbin, &host, port, &user, &remote_path, &local_path);
                    Message::ScpOpCompleted(r.map(|_| crate::scp_browser::ScpOp::Download))
                },
                |m| m,
            )
        }
        Message::ScpLocalDelete => {
            let Some(idx) = state.scp_browser.local_selected else { return iced::Task::none(); };
            let Some(entry) = state.scp_browser.local_entries.get(idx).cloned() else { return iced::Task::none(); };
            if entry.is_parent() {
                state.scp_browser.status = "Cannot delete '..'.".into();
                return iced::Task::none();
            }
            let path = crate::scp_browser::join_local(&state.scp_browser.local_cwd, &entry.name);
            state.scp_browser.busy = true;
            state.scp_browser.status = format!("Deleting local {}...", entry.name);
            iced::Task::perform(
                async move {
                    let r = crate::scp_browser::delete_local(&path);
                    Message::ScpOpCompleted(r.map(|_| crate::scp_browser::ScpOp::DeleteLocal))
                },
                |m| m,
            )
        }
        Message::ScpRemoteDelete => {
            let Some(idx) = state.scp_browser.remote_selected else { return iced::Task::none(); };
            let Some(entry) = state.scp_browser.remote_entries.get(idx).cloned() else { return iced::Task::none(); };
            if entry.is_parent() {
                state.scp_browser.status = "Cannot delete '..'.".into();
                return iced::Task::none();
            }
            let path = if state.scp_browser.remote_cwd.is_empty() || state.scp_browser.remote_cwd == "~" {
                entry.name.clone()
            } else {
                crate::scp_browser::join_remote(&state.scp_browser.remote_cwd, &entry.name)
            };
            let host = state.scp_browser.connected_host.clone();
            let port = state.scp_browser.connected_port;
            let user = state.scp_browser.connected_user.clone();
            let backend = state.configs.scp_backend;
            let sshbin = state.configs.sshbin.clone();
            state.scp_browser.busy = true;
            state.scp_browser.status = format!("Deleting remote {}...", entry.name);
            iced::Task::perform(
                async move {
                    let r = if entry.is_dir {
                        crate::scp_browser::delete_remote_dir_recursive(backend, &sshbin, &host, port, &user, &path)
                    } else {
                        crate::scp_browser::delete_remote_file(backend, &sshbin, &host, port, &user, &path)
                    };
                    Message::ScpOpCompleted(r.map(|_| crate::scp_browser::ScpOp::DeleteRemote))
                },
                |m| m,
            )
        }
        Message::ScpMkdirShow(side) => {
            state.scp_browser.mkdir_modal = crate::state::ScpMkdirModalState {
                visible: true,
                side,
                name: String::new(),
            };
            iced::Task::none()
        }
        Message::ScpMkdirNameChanged(s) => {
            state.scp_browser.mkdir_modal.name = s;
            iced::Task::none()
        }
        Message::ScpMkdirDo => {
            let modal = state.scp_browser.mkdir_modal.clone();
            if modal.name.is_empty() {
                state.scp_browser.status = "Folder name cannot be empty.".into();
                return iced::Task::none();
            }
            state.scp_browser.mkdir_modal.visible = false;
            match modal.side {
                crate::state::ScpSide::Local => {
                    let parent = state.scp_browser.local_cwd.clone();
                    let name = modal.name.clone();
                    state.scp_browser.busy = true;
                    state.scp_browser.status = format!("Creating local folder {name}...");
                    iced::Task::perform(
                        async move {
                            let r = crate::scp_browser::mkdir_local(&parent, &name);
                            Message::ScpOpCompleted(r.map(|_| crate::scp_browser::ScpOp::MkdirLocal))
                        },
                        |m| m,
                    )
                }
                crate::state::ScpSide::Remote => {
                    let host = state.scp_browser.connected_host.clone();
                    let port = state.scp_browser.connected_port;
                    let user = state.scp_browser.connected_user.clone();
                    let base = state.scp_browser.remote_cwd.clone();
                    let path = crate::scp_browser::join_remote(&base, &modal.name);
                    let backend = state.configs.scp_backend;
                    let sshbin = state.configs.sshbin.clone();
                    state.scp_browser.busy = true;
                    state.scp_browser.status = format!("Creating remote folder {path}...");
                    iced::Task::perform(
                        async move {
                            let r = crate::scp_browser::mkdir_remote(backend, &sshbin, &host, port, &user, &path);
                            Message::ScpOpCompleted(r.map(|_| crate::scp_browser::ScpOp::MkdirRemote))
                        },
                        |m| m,
                    )
                }
            }
        }
        Message::ScpMkdirCancel => {
            state.scp_browser.mkdir_modal.visible = false;
            iced::Task::none()
        }
        Message::ScpLocalListingLoaded(r) => {
            state.scp_browser.busy = false;
            match r {
                Ok(entries) => {
                    state.scp_browser.local_entries = entries;
                    state.scp_browser.local_selected = None;
                    state.scp_browser.status = format!("Local: {} entries", state.scp_browser.local_entries.len());
                }
                Err(e) => {
                    state.scp_browser.status = format!("Local listing failed: {e}");
                }
            }
            iced::Task::none()
        }
        Message::ScpRemoteListingLoaded(r) => {
            state.scp_browser.busy = false;
            match r {
                Ok(entries) => {
                    state.scp_browser.remote_entries = entries;
                    state.scp_browser.remote_selected = None;
                    state.scp_browser.status = format!("Remote: {} entries", state.scp_browser.remote_entries.len());
                }
                Err(e) => {
                    state.scp_browser.status = format!("Remote listing failed: {e}");
                }
            }
            iced::Task::none()
        }
        Message::ScpOpCompleted(r) => {
            state.scp_browser.busy = false;
            match r {
                Ok(op) => {
                    state.scp_browser.status = format!("{op:?} completed");
                    // Refresh whichever side(s) need it.
                    let local_refresh = matches!(
                        op,
                        crate::scp_browser::ScpOp::Upload
                            | crate::scp_browser::ScpOp::Download
                            | crate::scp_browser::ScpOp::DeleteLocal
                            | crate::scp_browser::ScpOp::MkdirLocal
                    );
                    let remote_refresh = matches!(
                        op,
                        crate::scp_browser::ScpOp::Upload
                            | crate::scp_browser::ScpOp::Download
                            | crate::scp_browser::ScpOp::DeleteRemote
                            | crate::scp_browser::ScpOp::MkdirRemote
                    );
                    let mut tasks = Vec::new();
                    if local_refresh {
                        let path = state.scp_browser.local_cwd.clone();
                        tasks.push(iced::Task::perform(
                            async move {
                                let r = crate::scp_browser::list_local(&path);
                                Message::ScpLocalListingLoaded(r)
                            },
                            |m| m,
                        ));
                    }
                    if remote_refresh {
                        let host = state.scp_browser.connected_host.clone();
                        let port = state.scp_browser.connected_port;
                        let user = state.scp_browser.connected_user.clone();
                        let path = state.scp_browser.remote_cwd.clone();
                        let backend = state.configs.scp_backend;
                        let sshbin = state.configs.sshbin.clone();
                        tasks.push(iced::Task::perform(
                            async move {
                                let r = crate::scp_browser::list_remote(backend, &sshbin, &host, port, &user, &path);
                                Message::ScpRemoteListingLoaded(r)
                            },
                            |m| m,
                        ));
                    }
                    if tasks.is_empty() {
                        iced::Task::none()
                    } else {
                        iced::Task::batch(tasks)
                    }
                }
                Err(e) => {
                    state.scp_browser.status = format!("Operation failed: {e}");
                    iced::Task::none()
                }
            }
        }
    }
}

/// Handle a file-picker completion. The "purpose" tag tells us what to do
/// with the chosen path.
fn handle_file_picked(state: &mut Shellm, purpose: crate::message::FilePickPurpose, path: Option<PathBuf>) -> iced::Task<Message> {
    let Some(p) = path else { return iced::Task::none(); };
    match purpose {
        crate::message::FilePickPurpose::ProfileIdentity => {
            state.editing_profile.identity = p;
            iced::Task::none()
        }
        crate::message::FilePickPurpose::ProfileCfgfile => {
            state.editing_profile.cfgfile = p;
            iced::Task::none()
        }
        crate::message::FilePickPurpose::ConfigBin(bin) => {
            match bin {
                ConfigBin::Ssh => state.configs.sshbin = p.to_string_lossy().into(),
                ConfigBin::Keygen => state.configs.keygenbin = p.to_string_lossy().into(),
                ConfigBin::Agent => state.configs.agentbin = p.to_string_lossy().into(),
                ConfigBin::Add => state.configs.addbin = p.to_string_lossy().into(),
                ConfigBin::Askpass => state.configs.askpassbin = p.to_string_lossy().into(),
                ConfigBin::Scp => state.configs.scpbin = p.to_string_lossy().into(),
                ConfigBin::Browser => state.configs.browserbin = p.to_string_lossy().into(),
            }
            iced::Task::none()
        }
        crate::message::FilePickPurpose::KeygenFile => {
            state.keygen_dialog.file = p.to_string_lossy().into_owned();
            iced::Task::none()
        }
        crate::message::FilePickPurpose::AddIdentity => {
            let configs = state.configs.clone();
            iced::Task::perform(
                async move {
                    let r = crate::agent::add_identity(&configs, &p).map_err(|e| e.to_string());
                    Message::IdentityAdded(r)
                },
                |m| m,
            )
        }
        crate::message::FilePickPurpose::SetDefIdent => {
            state.configs.defident = Some(p);
            let _ = state.configs.save();
            state.set_status("Default identity set");
            iced::Task::none()
        }
        crate::message::FilePickPurpose::DistributeKeyPick => {
            state.key_dist_wizard.selected_key = p.to_string_lossy().into_owned();
            state.key_dist_wizard.step = 2;
            iced::Task::none()
        }
    }
}

/// Build and launch the key-distribution script for the current wizard state.
fn finish_key_distribution(state: &mut Shellm) {
    let wiz = &state.key_dist_wizard;
    let Some(key_path) = std::path::Path::new(&wiz.selected_key).canonicalize().ok()
        .or_else(|| Some(std::path::PathBuf::from(&wiz.selected_key)))
    else {
        state.set_status("Invalid key path");
        return;
    };
    let targets: Vec<(String, crate::data::Profile)> = wiz
        .selected_targets
        .iter()
        .filter_map(|n| state.profiles.get(n).map(|p| (n.clone(), p.clone())))
        .collect();
    if targets.is_empty() {
        state.set_status("No targets selected");
        return;
    }
    let script = crate::ssh::command::build_keydist_script(&key_path, &targets, &state.configs);
    let _ = crate::ssh::launch_interactive(
        &state.configs,
        "shellm key distribution",
        &script,
    );
    let _ = append(&HistoryEntry::new(
        HistCategory::Keydist,
        format!("{} -> {}", key_path.display(), wiz.selected_targets.join(", ")),
    ));
    state.set_status("Key distribution launched");
}

/// Read remote `~/.shosts` and `~/.ssh/authorized_keys` via scp.
fn read_remote_acct(host: &str, port: u16, user: &str, scpbin: &str) -> Result<(String, String), String> {
    let tmp = crate::data::paths::runfiles_dir().join(format!("ram.{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;

    let target = format!("{}@{}:", user, host);
    let port_arg = format!("-P {}", port);

    // Fetch ~/.shosts.
    let shosts_local = tmp.join(".shosts");
    let out = std::process::Command::new(scpbin)
        .arg(&port_arg)
        .arg(format!("{}{}.shosts", target, ""))
        .arg(&shosts_local)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("scp .shosts failed: {}", String::from_utf8_lossy(&out.stderr)));
    }

    // Fetch ~/.ssh/authorized_keys.
    let authkeys_local = tmp.join("authorized_keys");
    let out = std::process::Command::new(scpbin)
        .arg(&port_arg)
        .arg(format!("{}.ssh/authorized_keys", target))
        .arg(&authkeys_local)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("scp authorized_keys failed: {}", String::from_utf8_lossy(&out.stderr)));
    }

    let shosts = std::fs::read_to_string(&shosts_local).unwrap_or_default();
    let auth_keys = std::fs::read_to_string(&authkeys_local).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&tmp);
    Ok((shosts, auth_keys))
}

/// Write remote `~/.shosts` and `~/.ssh/authorized_keys` via scp.
fn write_remote_acct(host: &str, port: u16, user: &str, scpbin: &str, shosts: &str, auth_keys: &str) -> Result<(), String> {
    let tmp = crate::data::paths::runfiles_dir().join(format!("ram.write.{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;

    let shosts_local = tmp.join(".shosts");
    std::fs::write(&shosts_local, shosts).map_err(|e| e.to_string())?;

    let authkeys_local = tmp.join("authorized_keys");
    std::fs::write(&authkeys_local, auth_keys).map_err(|e| e.to_string())?;

    let target = format!("{}@{}:", user, host);
    let port_arg = format!("-P {}", port);

    let out = std::process::Command::new(scpbin)
        .arg(&port_arg)
        .arg(&shosts_local)
        .arg(&target)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("scp .shosts failed: {}", String::from_utf8_lossy(&out.stderr)));
    }

    let out = std::process::Command::new(scpbin)
        .arg(&port_arg)
        .arg(&authkeys_local)
        .arg(format!("{}.ssh", target))
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!("scp authorized_keys failed: {}", String::from_utf8_lossy(&out.stderr)));
    }

    let _ = std::fs::remove_dir_all(&tmp);
    Ok(())
}

/// Commit the in-dialog forwards back into the editing profile.
fn commit_forwards(state: &mut Shellm, kind: ForwardKind) {
    let entries: Vec<crate::data::Forward> = state
        .forwards_dialog
        .entries
        .iter()
        .filter_map(|(i, h, o, c)| {
            let i: u16 = i.parse().ok()?;
            let o: u16 = o.parse().ok()?;
            Some(crate::data::Forward {
                listen_port: i,
                host: h.clone(),
                target_port: o,
                comment: c.clone(),
            })
        })
        .collect();
    match kind {
        ForwardKind::Local => state.editing_profile.lfs = entries,
        ForwardKind::Remote => state.editing_profile.rfs = entries,
    }
}
