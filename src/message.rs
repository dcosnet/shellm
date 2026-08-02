//! Centralized message type for the shellm iced app.

use crate::data::{KeyType, Profile, ScpBackend, TerminalKind, SftpClient};
use std::path::PathBuf;

/// Which top-level tab is visible on the main window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Connections,
    Profiles,
    KeysAgent,
    Configs,
    ScpBrowser,
}

/// All possible UI events.
#[derive(Debug, Clone)]
pub enum Message {
    /// No-op (used by some widgets that don't need to do anything).
    None,

    // ---- Tab / window control ----
    SwitchTab(Tab),
    ToggleSatellite,
    Exit,

    // ---- Connections page ----
    ConnectionSelected(usize),
    ConnectionActivated(usize),
    ConnectionRightClick(usize),
    ConnectSelected,
    /// Open the SCP browser tab (the default file-transfer mechanism,
    /// which uses scp+ssh under the hood). This is the primary "file
    /// transfer" action on the Connections tab and context menu.
    ConnectScpSelected,
    /// Launch the configured external SFTP GUI client (FileZilla,
    /// Nautilus, Konqueror) via an `sftp://` URL. Opt-in alternative
    /// to the SCP browser for users who prefer a standalone GUI client.
    LaunchExternalSftp,
    MultiConnect(MultiConnectMode),
    NewConnection,
    EditSelectedConnection,
    DeleteSelectedConnection,

    // ---- Profiles page ----
    ProfileSelected(usize),
    ProfileNameChanged(String),
    ProfileTitleChanged(String),
    ProfileHostChanged(String),
    ProfileUserChanged(String),
    ProfileAskUserToggled(bool),
    ProfilePortChanged(String),
    ProfileCommandChanged(String),
    ProfileNoExecToggled(bool),
    ProfileSubsysChanged(String),
    ProfileIdentityChanged(String),
    BrowseIdentity,
    ProfileCfgfileChanged(String),
    BrowseCfgfile,
    ProfileAlgoChanged(String),
    ProfileCompressToggled(bool),
    ProfileCompressValChanged(u8),
    ProfileCheckboxChanged(ProfileCheckbox, bool),
    ProfileSshVerChanged(u8),
    ProfileIpVerChanged(u8),
    ProfileGatewayToggled(bool),
    SaveProfile,
    DeleteProfile,
    LoadProfile,
    NewProfile,

    // ---- Forwards dialogs ----
    OpenLocalForwards,
    OpenRemoteForwards,
    AddForward(ForwardKind, String, String, String, String), // kind, in_port, host, out_port, comment
    DelForward(ForwardKind, usize),
    ForwardSelected(ForwardKind, usize),
    CloseForwardsDialog,
    InsertProtoPort(String),

    // ---- Keys / Agent page ----
    OpenKeygenDialog,
    OpenHostkeysDialog,
    OpenKeydistWizard,
    ManageAgent(AgentAction),

    // ---- Configs page ----
    ConfigBinChanged(ConfigBin, String),
    BrowseConfigBin(ConfigBin),
    ConfigTerminalChanged(TerminalKind),
    ConfigSftpChanged(SftpClient),
    ConfigScpBackendChanged(ScpBackend),
    ConfigBrowserChanged(String),
    SaveConfigs,

    // ---- Dialogs ----
    AskUserOk(String),
    AskUserCancel,
    Confirm(ConfirmKind, bool),
    ShowMessage(String),
    CloseMessage,
    OpenAbout,
    CloseAbout,
    OpenHistory,
    CloseHistory,
    OpenTrace,
    CloseTrace,
    OpenColors,
    CloseColors,
    OpenFonts,
    CloseFonts,
    ShowAgentInfo,
    CloseAgentInfo,
    OpenKeyInfo(PathBuf),
    CloseKeyInfo,

    // ---- Key generation dialog ----
    KeygenCommentChanged(String),
    KeygenFileChanged(String),
    KeygenBrowseFile,
    KeygenPassChanged(String),
    KeygenPass2Changed(String),
    KeygenNoPassToggled(bool),
    KeygenTypeChanged(KeyType),
    KeygenGenerate,
    KeygenClose,
    KeygenRefreshList,
    KeygenShowInfo(String),
    KeygenDeleteKey(String),
    KeygenChangePassStart(String),
    KeygenChangePassOldChanged(String),
    KeygenChangePassNew1Changed(String),
    KeygenChangePassNew2Changed(String),
    KeygenChangePassCommentChanged(String),
    KeygenChangePassDo,
    KeygenChangePassClose,

    // ---- Hostkeys dialog ----
    HostkeyDelete(String),
    HostkeyClose,

    // ---- Background tasks ----
    AgentLaunched(Result<crate::agent::AgentInfo, String>),
    AgentKilled,
    AgentInfoLoaded(String),
    IdentityAdded(Result<(), String>),
    IdentityRemoved(Result<(), String>),
    KeyInfoLoaded(Result<crate::keygen::KeyInfo, String>),
    KeyPairGenerated(Result<(), String>),
    PassphraseChanged(Result<(), String>),
    HostkeyDeleted(Result<(), String>),
    StatusUpdate(String),
    ExternalAgentDetected(Option<crate::agent::AgentInfo>),
    ProfilesRefreshed(Vec<(String, Profile)>),
    ConfigsSaved,
    ProfileSaved(String),
    ProfileDeleted,
    HistoryLoaded(Vec<crate::data::history::HistoryEntry>),
    TraceLoaded(String),
    LaunchResult(String),

    // ---- Status bar ----
    ClearStatus,

    // ---- File picker (async) ----
    /// A file-picker operation completed. The "purpose" tag tells us what to
    /// do with the resulting path (or `None` if the user cancelled).
    FilePicked(FilePickPurpose, Option<PathBuf>),

    // ---- Ask-for-user modal ----
    AskUserShow(String),               // open the modal with a prompt
    AskUserInputChanged(String),
    AskUserSubmit,
    AskUserCancelRequest,

    // ---- Key distribution wizard ----
    KeyDistPickKey(String),
    KeyDistPickTarget(String),
    KeyDistNextStep,
    KeyDistPrevStep,
    KeyDistFinish,
    KeyDistCancel,

    // ---- Colors & Fonts dialogs ----
    ColorsFieldChanged(ColorsField, String),
    ColorsDefaultToggled(ColorsField, bool),
    ColorsSave,
    FontsShow,
    FontsFontFamilyChanged(String),
    FontsSizeChanged(u32),
    FontsBoldToggled(bool),
    FontsItalicToggled(bool),
    FontsSystemToggled(bool),
    FontsSave,
    FontsClose,

    // ---- Profile export ----
    ExportProfileShow,
    ExportProfileFormatChanged(ExportFormat),
    ExportProfileDo,
    ExportProfileClose,
    ExportProfileResult(String),

    // ---- Remote account manager ----
    RemoteAcctOpen,
    RemoteAcctShostsChanged(String),
    RemoteAcctAuthKeysChanged(String),
    RemoteAcctWrite,
    RemoteAcctCancel,
    RemoteAcctReadResult(Result<(String, String), String>), // (shosts, authkeys)
    RemoteAcctWriteResult(Result<(), String>),

    // ---- GPG data protection ----
    ProtectDataToggle(bool),
    ProtectDataPassphraseShow,
    ProtectDataPassphraseChanged(String),
    ProtectDataEncrypt,
    ProtectDataDecrypt,
    ProtectDataResult(Result<(), String>),

    // ---- Launcher checkbox (configs) ----
    LauncherToggled(bool),

    // ---- Context menu ----
    ContextMenuShow(usize),
    ContextMenuClose,

    // ---- SCP browser (dual-pane) ----
    ScpConnect(String),                 // profile name to connect to
    ScpDisconnect,
    ScpLocalRefresh,
    ScpRemoteRefresh,
    ScpLocalSelect(usize),
    ScpRemoteSelect(usize),
    /// Single-click activate: selects the entry, and if it's a directory,
    /// navigates into it. If the entry is `..`, navigates up.
    ScpLocalActivate(usize),
    ScpRemoteActivate(usize),
    ScpLocalUp,
    ScpRemoteUp,
    ScpLocalPathInputChanged(String),
    ScpRemotePathInputChanged(String),
    ScpLocalGoTo,                       // apply path bar
    ScpRemoteGoTo,
    ScpUpload,                          // local -> remote (selected local entry)
    ScpDownload,                        // remote -> local (selected remote entry)
    ScpLocalDelete,
    ScpRemoteDelete,
    ScpMkdirShow(crate::state::ScpSide),
    ScpMkdirNameChanged(String),
    ScpMkdirDo,
    ScpMkdirCancel,

    // Async results from scp_browser operations.
    ScpLocalListingLoaded(Result<Vec<crate::scp_browser::FileEntry>, String>),
    ScpRemoteListingLoaded(Result<Vec<crate::scp_browser::FileEntry>, String>),
    ScpOpCompleted(Result<crate::scp_browser::ScpOp, String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiConnectMode {
    Cssh,
    Multixterm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileCheckbox {
    NoAgentForward,
    NoX11Forward,
    StrictHost,
    NoPrivPort,
    Fork,
    Quiet,
    Verbose,
    ConnWait,
    TermIcon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ForwardKind {
    #[default]
    Local,
    Remote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentAction {
    Launch,
    Kill,
    Info,
    AddIdentity,
    RemoveIdentity(usize),
    SetDefIdent,
    RmDefIdent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigBin {
    Ssh,
    Keygen,
    Agent,
    Add,
    Askpass,
    Scp,
    Browser,
}

impl ConfigBin {
    pub fn label(self) -> &'static str {
        match self {
            ConfigBin::Ssh => "SSH",
            ConfigBin::Keygen => "SSH-Keygen",
            ConfigBin::Agent => "SSH-Agent",
            ConfigBin::Add => "SSH-Add",
            ConfigBin::Askpass => "SSH-Askpass",
            ConfigBin::Scp => "SCP",
            ConfigBin::Browser => "WWW browser",
        }
    }

    pub fn all() -> &'static [ConfigBin] {
        &[
            ConfigBin::Ssh,
            ConfigBin::Keygen,
            ConfigBin::Agent,
            ConfigBin::Add,
            ConfigBin::Askpass,
            ConfigBin::Scp,
            ConfigBin::Browser,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConfirmKind {
    DeleteConnection,
    DeleteProfile,
    DeleteKey,
    DeleteHostkey,
    OverwriteKey,
    Exit,
    #[default]
    Generic,
}

/// What a file-picker invocation is for. Tagged onto `Message::FilePicked`
/// so the update function knows what to do with the chosen path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePickPurpose {
    ProfileIdentity,
    ProfileCfgfile,
    ConfigBin(ConfigBin),
    KeygenFile,
    AddIdentity,
    SetDefIdent,
    DistributeKeyPick,
}

/// Color field tag for the Colors dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorsField {
    Fore,
    Back,
    EntFore,
    EntBack,
    ListFore,
    ListBack,
}

/// Profile export format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportFormat {
    #[default]
    ShellScript,
    SshConfig,
    GnomeIcon,
    KdeIcon,
}

impl ExportFormat {
    pub fn all() -> &'static [ExportFormat] {
        &[
            ExportFormat::ShellScript,
            ExportFormat::SshConfig,
            ExportFormat::GnomeIcon,
            ExportFormat::KdeIcon,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            ExportFormat::ShellScript => "Shell script (.sh)",
            ExportFormat::SshConfig => "SSH config file entry",
            ExportFormat::GnomeIcon => "GNOME desktop icon",
            ExportFormat::KdeIcon => "KDE desktop icon",
        }
    }
}

impl std::fmt::Display for ExportFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}
