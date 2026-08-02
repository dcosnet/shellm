//! Top-level shellm application state.
//!
//! (The `Shellm` struct holds all GUI state. The on-disk data directory
//! is `~/.shellm/` — see `data::paths`.)

use std::collections::BTreeMap;

use crate::data::{
    history::HistoryEntry,
    Configs, KeyType, Profile,
};
use crate::message::{
    ConfirmKind, ForwardKind, ProfileCheckbox, Tab,
};

/// State of the Ask-User dialog.
#[derive(Debug, Clone, Default)]
pub struct AskUserState {
    pub prompt: String,
    pub value: String,
    pub kind: AskUserKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AskUserKind {
    #[default]
    User,
    MakeDir,
    ProtectData,
}

/// State of the keygen dialog.
#[derive(Debug, Clone)]
pub struct KeygenDialogState {
    pub comment: String,
    pub file: String,
    pub pass1: String,
    pub pass2: String,
    pub no_pass: bool,
    pub key_type: KeyType,
    pub keys_list: Vec<String>,
    pub change_pass: ChangePassState,
}

#[derive(Debug, Clone, Default)]
pub struct ChangePassState {
    pub target_key: String,
    pub old_pass: String,
    pub new_pass1: String,
    pub new_pass2: String,
    pub comment: String,
    pub visible: bool,
}

impl Default for KeygenDialogState {
    fn default() -> Self {
        Self {
            comment: String::new(),
            file: String::new(),
            pass1: String::new(),
            pass2: String::new(),
            no_pass: false,
            key_type: KeyType::Dsa,
            keys_list: Vec::new(),
            change_pass: ChangePassState::default(),
        }
    }
}

/// State of the forwards editor dialog.
#[derive(Debug, Clone, Default)]
pub struct ForwardsDialogState {
    pub kind: ForwardKind,
    pub entries: Vec<(String, String, String, String)>, // in_port, host, out_port, comment
    pub selected: Option<usize>,
    pub new_in_port: String,
    pub new_host: String,
    pub new_out_port: String,
    pub new_comment: String,
}

/// State of the message dialog.
#[derive(Debug, Clone, Default)]
pub struct MessageDialogState {
    pub text: String,
    pub visible: bool,
}

/// State of the confirm dialog.
#[derive(Debug, Clone, Default)]
pub struct ConfirmDialogState {
    pub kind: ConfirmKind,
    pub text: String,
    pub visible: bool,
}

/// State of the hostkeys dialog.
#[derive(Debug, Clone, Default)]
pub struct HostkeysDialogState {
    pub entries: Vec<(String, String)>, // (host, keytype)
    pub visible: bool,
}

/// State of the agent-info dialog.
#[derive(Debug, Clone, Default)]
pub struct AgentInfoDialogState {
    pub text: String,
    pub visible: bool,
}

/// State of the key-info dialog.
#[derive(Debug, Clone, Default)]
pub struct KeyInfoDialogState {
    pub fingerprint: String,
    pub bubblebabble: String,
    pub visible: bool,
}

/// State of the history dialog.
#[derive(Debug, Clone, Default)]
pub struct HistoryDialogState {
    pub entries: Vec<HistoryEntry>,
    pub visible: bool,
}

/// State of the trace dialog.
#[derive(Debug, Clone, Default)]
pub struct TraceDialogState {
    pub text: String,
    pub visible: bool,
}

/// State of the colors dialog.
#[derive(Debug, Clone, Default)]
pub struct ColorsDialogState {
    pub visible: bool,
    pub fore: String,
    pub back: String,
    pub entfore: String,
    pub entback: String,
    pub listfore: String,
    pub listback: String,
    pub fore_default: bool,
    pub back_default: bool,
    pub entfore_default: bool,
    pub entback_default: bool,
    pub listfore_default: bool,
    pub listback_default: bool,
}

/// State of the about dialog.
#[derive(Debug, Clone, Default)]
pub struct AboutDialogState {
    pub visible: bool,
}

/// State of the key-distribution wizard.
#[derive(Debug, Clone, Default)]
pub struct KeyDistWizardState {
    pub visible: bool,
    pub step: u8, // 1=key, 2=host, 3=confirm
    pub selected_key: String,
    pub selected_targets: Vec<String>, // profile names
    pub message: String,
}

/// State of the ask-for-user modal.
#[derive(Debug, Clone, Default)]
pub struct AskUserModalState {
    pub visible: bool,
    pub prompt: String,
    pub value: String,
    /// Set to `Some(...)` when the modal is opened to fulfil a specific
    /// pending operation (e.g. an SSH connect for a profile that has
    /// `askuserspec` set). The variant tells us what to do when the user
    /// submits a value.
    pub pending: Option<PendingOp>,
}

/// What operation is waiting on the ask-for-user modal.
#[derive(Debug, Clone)]
pub enum PendingOp {
    /// Connect to the named profile, using the entered user.
    ConnectForProfile { profile_name: String },
}

impl Default for PendingOp {
    fn default() -> Self {
        PendingOp::ConnectForProfile { profile_name: String::new() }
    }
}

/// State of the profile export dialog.
#[derive(Debug, Clone, Default)]
pub struct ExportDialogState {
    pub visible: bool,
    pub format: crate::message::ExportFormat,
    pub result_message: String,
}

/// State of the remote account manager dialog.
#[derive(Debug, Clone, Default)]
pub struct RemoteAcctDialogState {
    pub visible: bool,
    pub target_profile: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub shosts: String,
    pub auth_keys: String,
    pub status: String,
}

/// State of the GPG data protection dialog.
#[derive(Debug, Clone, Default)]
pub struct ProtectDataDialogState {
    pub visible: bool,
    pub passphrase: String,
    pub status: String,
}

/// State of the fonts dialog.
#[derive(Debug, Clone, Default)]
pub struct FontsDialogState {
    pub visible: bool,
    pub fontfam: String,
    pub fontsize: u32,
    pub bold: bool,
    pub italic: bool,
    pub sysfonts: bool,
}

/// State of the right-click context menu on the connections list.
#[derive(Debug, Clone, Default)]
pub struct ContextMenuState {
    pub visible: bool,
    pub connection_idx: usize,
}

/// State of the dual-pane SCP browser tab.
#[derive(Debug, Clone)]
pub struct ScpBrowserState {
    /// Local current working directory.
    pub local_cwd: std::path::PathBuf,
    /// Local file listing.
    pub local_entries: Vec<crate::scp_browser::FileEntry>,
    /// Index of the selected entry in `local_entries` (None = no selection).
    pub local_selected: Option<usize>,
    /// Text the user is typing into the local path bar.
    pub local_path_input: String,

    /// Remote current working directory (as the remote sshd sees it).
    pub remote_cwd: String,
    pub remote_entries: Vec<crate::scp_browser::FileEntry>,
    pub remote_selected: Option<usize>,
    pub remote_path_input: String,

    /// The profile we're currently connected to (None = disconnected).
    pub connected_profile: Option<String>,
    pub connected_host: String,
    pub connected_port: u16,
    pub connected_user: String,

    /// Status line at the bottom of the browser.
    pub status: String,
    /// True when an async operation is in flight (disables controls).
    pub busy: bool,

    /// Mkdir modal state.
    pub mkdir_modal: ScpMkdirModalState,
}

#[derive(Debug, Clone, Default)]
pub struct ScpMkdirModalState {
    pub visible: bool,
    /// "local" or "remote" — which side the new directory should be created on.
    pub side: ScpSide,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScpSide {
    #[default]
    Local,
    Remote,
}

impl Default for ScpBrowserState {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("/"));
        Self {
            local_cwd: home.clone(),
            local_entries: Vec::new(),
            local_selected: None,
            local_path_input: home.to_string_lossy().into_owned(),

            remote_cwd: String::new(),
            remote_entries: Vec::new(),
            remote_selected: None,
            remote_path_input: String::new(),

            connected_profile: None,
            connected_host: String::new(),
            connected_port: 22,
            connected_user: String::new(),

            status: "Pick a profile and click Connect.".into(),
            busy: false,
            mkdir_modal: ScpMkdirModalState::default(),
        }
    }
}

/// The top-level application state.
pub struct Shellm {
    pub configs: Configs,
    pub profiles: BTreeMap<String, Profile>,
    /// Profile names in display order (sorted alphabetically by name).
    pub profile_order: Vec<String>,
    pub active_tab: Tab,
    pub satellite_mode: bool,

    /// Currently-edited profile on the Profiles tab.
    pub editing_profile: Profile,
    /// File-name stem of the profile currently being edited.
    pub editing_profile_name: String,

    /// Indices of selected connections on the Connections tab.
    pub selected_connections: Vec<usize>,

    /// Agent state.
    pub agent_state: crate::agent::AgentState,
    pub agent_info: crate::agent::AgentInfo,
    pub identities: Vec<String>,

    /// Dialog states.
    pub ask_user: AskUserState,
    pub keygen_dialog: KeygenDialogState,
    pub forwards_dialog: ForwardsDialogState,
    pub message_dialog: MessageDialogState,
    pub confirm_dialog: ConfirmDialogState,
    pub hostkeys_dialog: HostkeysDialogState,
    pub agent_info_dialog: AgentInfoDialogState,
    pub key_info_dialog: KeyInfoDialogState,
    pub history_dialog: HistoryDialogState,
    pub trace_dialog: TraceDialogState,
    pub colors_dialog: ColorsDialogState,
    pub about_dialog: AboutDialogState,
    pub key_dist_wizard: KeyDistWizardState,

    // New dialogs added in the modern port.
    pub ask_user_modal: AskUserModalState,
    pub export_dialog: ExportDialogState,
    pub remote_acct_dialog: RemoteAcctDialogState,
    pub protect_data_dialog: ProtectDataDialogState,
    pub fonts_dialog: FontsDialogState,
    pub context_menu: ContextMenuState,
    pub scp_browser: ScpBrowserState,

    /// Status bar (left).
    pub status: String,
    /// Last command launched (for the trace dialog display).
    pub last_command: String,

    /// Pending async operation? If true, controls are disabled.
    pub busy: bool,

    /// Visibility flag for the forwards dialog.
    pub forwards_dialog_visible: bool,

    /// Visibility flag for the keygen (manage-keypairs) dialog.
    pub keygen_dialog_visible: bool,
}

impl Default for Shellm {
    fn default() -> Self {
        Self {
            configs: Configs::default(),
            profiles: BTreeMap::new(),
            profile_order: Vec::new(),
            active_tab: Tab::Connections,
            satellite_mode: false,
            editing_profile: Profile::default(),
            editing_profile_name: String::new(),
            selected_connections: Vec::new(),
            agent_state: crate::agent::AgentState::None,
            agent_info: crate::agent::AgentInfo::default(),
            identities: Vec::new(),
            ask_user: AskUserState::default(),
            keygen_dialog: KeygenDialogState::default(),
            forwards_dialog: ForwardsDialogState::default(),
            message_dialog: MessageDialogState::default(),
            confirm_dialog: ConfirmDialogState::default(),
            hostkeys_dialog: HostkeysDialogState::default(),
            agent_info_dialog: AgentInfoDialogState::default(),
            key_info_dialog: KeyInfoDialogState::default(),
            history_dialog: HistoryDialogState::default(),
            trace_dialog: TraceDialogState::default(),
            colors_dialog: ColorsDialogState::default(),
            about_dialog: AboutDialogState::default(),
            key_dist_wizard: KeyDistWizardState::default(),
            status: String::from("shellm ready"),
            last_command: String::new(),
            busy: false,
            forwards_dialog_visible: false,
            keygen_dialog_visible: false,
            ask_user_modal: AskUserModalState::default(),
            export_dialog: ExportDialogState::default(),
            remote_acct_dialog: RemoteAcctDialogState::default(),
            protect_data_dialog: ProtectDataDialogState::default(),
            fonts_dialog: FontsDialogState::default(),
            context_menu: ContextMenuState::default(),
            scp_browser: ScpBrowserState::default(),
        }
    }
}

impl Shellm {
    pub fn new() -> Self {
        let mut s = Self::default();
        // Boot sequence:
        // 1. Ensure ~/.shellm/ tree exists.
        let _ = crate::data::paths::ensure_shellm_tree();
        // 2. Load configs.
        s.configs = Configs::load();
        // 3. Refresh profiles from disk.
        s.refresh_profiles();
        // 4. Detect external agent.
        if let Some(info) = crate::agent::detect_external() {
            s.agent_state = crate::agent::AgentState::External;
            s.agent_info = info.clone();
            s.identities = info.identities.clone();
            s.status = "Accepted external agent".into();
        } else {
            s.agent_state = crate::agent::AgentState::None;
            s.identities.clear();
        }
        s
    }

    /// Re-read all profiles from disk into `self.profiles` / `profile_order`.
    pub fn refresh_profiles(&mut self) {
        self.profiles.clear();
        self.profile_order.clear();
        for name in Profile::list_names() {
            if let Ok(p) = Profile::load(&name) {
                self.profiles.insert(name.clone(), p);
                self.profile_order.push(name);
            }
        }
        // Sort by display title (the original showed them alphabetically
        // by title in the connections list).
        self.profile_order.sort_by(|a, b| {
            let pa = self.profiles.get(a).map(|p| p.title.clone()).unwrap_or_default();
            let pb = self.profiles.get(b).map(|p| p.title.clone()).unwrap_or_default();
            pa.cmp(&pb)
        });
    }

    /// Returns the list of (name, profile) pairs in display order.
    pub fn profiles_in_order(&self) -> Vec<(&String, &Profile)> {
        self.profile_order
            .iter()
            .filter_map(|n| self.profiles.get(n).map(|p| (n, p)))
            .collect()
    }

    /// Get the profile name for the connection at `idx` in the Connections
    /// tab list (which is sorted by title).
    pub fn connection_name_at(&self, idx: usize) -> Option<&String> {
        self.profile_order.get(idx)
    }

    /// Begin editing a new blank profile.
    pub fn new_profile(&mut self) {
        self.editing_profile = Profile::default();
        if let Some(user) = std::env::var("USER").ok() {
            self.editing_profile.user = user;
        }
        self.editing_profile_name = String::new();
        self.active_tab = Tab::Profiles;
    }

    /// Load a profile into the editor by name.
    pub fn load_profile_into_editor(&mut self, name: &str) {
        if let Some(p) = self.profiles.get(name).cloned() {
            self.editing_profile = p;
            self.editing_profile_name = name.to_string();
            self.active_tab = Tab::Profiles;
        }
    }

    /// Save the editor's profile to disk.
    pub fn save_editing_profile(&mut self) -> Result<String, String> {
        if self.editing_profile_name.is_empty() {
            // Derive a filename from the title.
            let stem = sanitize_filename(&self.editing_profile.title);
            if stem.is_empty() {
                return Err("Profile name is empty".into());
            }
            self.editing_profile_name = stem;
        }
        let name = self.editing_profile_name.clone();
        self.editing_profile
            .save(&name)
            .map_err(|e| e.to_string())?;
        self.refresh_profiles();
        Ok(name)
    }

    /// Delete the editor's profile from disk.
    pub fn delete_editing_profile(&mut self) -> Result<(), String> {
        if self.editing_profile_name.is_empty() {
            return Err("No profile loaded".into());
        }
        Profile::delete_file(&self.editing_profile_name).map_err(|e| e.to_string())?;
        self.editing_profile = Profile::default();
        self.editing_profile_name.clear();
        self.refresh_profiles();
        Ok(())
    }

    /// Update a checkbox field on the editing profile.
    pub fn set_profile_checkbox(&mut self, which: ProfileCheckbox, v: bool) {
        let p = &mut self.editing_profile;
        match which {
            ProfileCheckbox::NoAgentForward => p.noagentforward = v,
            ProfileCheckbox::NoX11Forward => p.x11forward = v,
            ProfileCheckbox::StrictHost => p.stricthost = v,
            ProfileCheckbox::NoPrivPort => p.nopriv = v,
            ProfileCheckbox::Fork => p.fork = v,
            ProfileCheckbox::Quiet => p.quiet = v,
            ProfileCheckbox::Verbose => p.verbose = v,
            ProfileCheckbox::ConnWait => p.connwait = v,
            ProfileCheckbox::TermIcon => p.termicon = v,
        }
    }

    /// Build the SSH command for a profile (using the local hostname).
    pub fn build_ssh(&self, p: &Profile) -> crate::ssh::SshCommand {
        let local_host = hostname();
        crate::ssh::build_ssh_command(p, &self.configs, &local_host)
    }

    /// Mark a status message (left side of status bar).
    pub fn set_status(&mut self, s: impl Into<String>) {
        self.status = s.into();
    }

    /// True if the forwards dialog is not currently shown. (Used by the
    /// overlay compositor to decide whether to render the dialog.)
    pub fn forwards_dialog_kind_is_default(&self) -> bool {
        !self.forwards_dialog_visible
    }
}

fn sanitize_filename(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' {
                c
            } else if c.is_ascii_whitespace() {
                '_'
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

pub fn hostname() -> String {
    if let Ok(h) = std::env::var("HOSTNAME") {
        if !h.is_empty() {
            return h;
        }
    }
    if let Ok(out) = std::process::Command::new("hostname").output() {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout).trim().to_string();
        }
    }
    "localhost".to_string()
}
