use serde::{Deserialize, Serialize};

use crate::ui;

/// The glyphs of `IconName` in `ui/icon.slint`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuIcon {
    #[default]
    None,
    AltRoute,
    Bolt,
    BugReport,
    Check,
    ChevronRight,
    Close,
    CloseFullscreen,
    ContentCopy,
    Dashboard,
    DriveFileMove,
    ExitToApp,
    FolderCode,
    FolderOpen,
    Keep,
    KeepOff,
    NetworkPing,
    OpenInFull,
    PriorityHigh,
    Public,
    RestartAlt,
    SettingsEthernet,
    Shield,
    Terminal,
    Tune,
    Warning,
}

impl From<MenuIcon> for ui::IconName {
    fn from(icon: MenuIcon) -> Self {
        match icon {
            MenuIcon::None => Self::None,
            MenuIcon::AltRoute => Self::AltRoute,
            MenuIcon::Bolt => Self::Bolt,
            MenuIcon::BugReport => Self::BugReport,
            MenuIcon::Check => Self::Check,
            MenuIcon::ChevronRight => Self::ChevronRight,
            MenuIcon::Close => Self::Close,
            MenuIcon::CloseFullscreen => Self::CloseFullscreen,
            MenuIcon::ContentCopy => Self::ContentCopy,
            MenuIcon::Dashboard => Self::Dashboard,
            MenuIcon::DriveFileMove => Self::DriveFileMove,
            MenuIcon::ExitToApp => Self::ExitToApp,
            MenuIcon::FolderCode => Self::FolderCode,
            MenuIcon::FolderOpen => Self::FolderOpen,
            MenuIcon::Keep => Self::Keep,
            MenuIcon::KeepOff => Self::KeepOff,
            MenuIcon::NetworkPing => Self::NetworkPing,
            MenuIcon::OpenInFull => Self::OpenInFull,
            MenuIcon::PriorityHigh => Self::PriorityHigh,
            MenuIcon::Public => Self::Public,
            MenuIcon::RestartAlt => Self::RestartAlt,
            MenuIcon::SettingsEthernet => Self::SettingsEthernet,
            MenuIcon::Shield => Self::Shield,
            MenuIcon::Terminal => Self::Terminal,
            MenuIcon::Tune => Self::Tune,
            MenuIcon::Warning => Self::Warning,
        }
    }
}
