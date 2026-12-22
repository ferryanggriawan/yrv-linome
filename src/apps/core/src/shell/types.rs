use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::KEY_CLOCK_FORMAT;
use crate::appearance::SCHEMA_INTERFACE;
use crate::error::{LinomeError, Result};

pub const MIN_OPACITY: f64 = 0.2;
pub const MAX_OPACITY: f64 = 1.0;
pub const MAX_CORNER_RADIUS: u32 = 28;
pub const MIN_DOCK_ICON_SIZE: u32 = 16;
pub const MAX_DOCK_ICON_SIZE: u32 = 64;
pub const MIN_TASKBAR_SIZE: u32 = 24;
pub const MAX_TASKBAR_SIZE: u32 = 96;
pub const DEFAULT_TRAY_DRAWER_PADDING: u32 = 8;
pub const MAX_TRAY_DRAWER_PADDING: u32 = 24;
pub const DEFAULT_TRAY_ICON_PADDING: u32 = 8;
pub const MAX_TRAY_ICON_PADDING: u32 = 24;
pub const DEFAULT_TRAY_DRAWER_COLUMNS: u32 = 3;
pub const MIN_TRAY_DRAWER_COLUMNS: u32 = 1;
pub const MAX_TRAY_DRAWER_COLUMNS: u32 = 10;

pub(super) fn default_tray_drawer_padding() -> u32 {
    DEFAULT_TRAY_DRAWER_PADDING
}

pub(super) fn default_tray_icon_padding() -> u32 {
    DEFAULT_TRAY_ICON_PADDING
}

pub(super) fn default_tray_drawer_columns() -> u32 {
    DEFAULT_TRAY_DRAWER_COLUMNS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ShellLayout {
    #[default]
    PanelAndDock,
    Taskbar,
}

impl ShellLayout {
    pub const ALL: &'static [ShellLayout] = &[ShellLayout::PanelAndDock, ShellLayout::Taskbar];

    pub fn as_str(self) -> &'static str {
        match self {
            ShellLayout::PanelAndDock => "panel-and-dock",
            ShellLayout::Taskbar => "taskbar",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ShellLayout::PanelAndDock => "Panel + Dock",
            ShellLayout::Taskbar => "Taskbar (Dash-to-Panel)",
        }
    }
}

impl fmt::Display for ShellLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ShellLayout {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "panel-and-dock" | "dock" | "panel_and_dock" => Ok(ShellLayout::PanelAndDock),
            "taskbar" | "dash-to-panel" | "panel" => Ok(ShellLayout::Taskbar),
            other => Err(LinomeError::InvalidValue {
                key: "shell.layout".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum ShellPosition {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

impl ShellPosition {
    pub const ALL: &'static [ShellPosition] = &[
        ShellPosition::Top,
        ShellPosition::Bottom,
        ShellPosition::Left,
        ShellPosition::Right,
    ];

    pub const DOCK_ALLOWED: &'static [ShellPosition] = &[
        ShellPosition::Left,
        ShellPosition::Bottom,
        ShellPosition::Right,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ShellPosition::Top => "TOP",
            ShellPosition::Bottom => "BOTTOM",
            ShellPosition::Left => "LEFT",
            ShellPosition::Right => "RIGHT",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ShellPosition::Top => "Top",
            ShellPosition::Bottom => "Bottom",
            ShellPosition::Left => "Left",
            ShellPosition::Right => "Right",
        }
    }
}

impl fmt::Display for ShellPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ShellPosition {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "top" => Ok(ShellPosition::Top),
            "bottom" => Ok(ShellPosition::Bottom),
            "left" => Ok(ShellPosition::Left),
            "right" => Ok(ShellPosition::Right),
            other => Err(LinomeError::InvalidValue {
                key: "shell.position".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ClockFormat {
    #[default]
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "12h")]
    H12,
}

impl ClockFormat {
    pub const ALL: &'static [ClockFormat] = &[ClockFormat::H24, ClockFormat::H12];

    pub fn as_str(self) -> &'static str {
        match self {
            ClockFormat::H24 => "24h",
            ClockFormat::H12 => "12h",
        }
    }
}

impl fmt::Display for ClockFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ClockFormat {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "24h" | "24" => Ok(ClockFormat::H24),
            "12h" | "12" => Ok(ClockFormat::H12),
            other => Err(LinomeError::InvalidValue {
                key: format!("{SCHEMA_INTERFACE}.{KEY_CLOCK_FORMAT}"),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShellStyleConfig {
    pub enabled: bool,
    pub base_theme: String,
    pub opacity: f64,
    pub corner_radius: u32,
}

impl Default for ShellStyleConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_theme: String::new(),
            opacity: 0.85,
            corner_radius: 12,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelConfig {
    pub clock_format: ClockFormat,
    pub clock_show_date: bool,
    pub clock_show_seconds: bool,
    pub show_battery_percentage: bool,
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self {
            clock_format: ClockFormat::H24,
            clock_show_date: true,
            clock_show_seconds: false,
            show_battery_percentage: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockConfig {
    pub position: ShellPosition,
    pub icon_size: u32,
    pub autohide: bool,
    pub extend_height: bool,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            position: ShellPosition::Bottom,
            icon_size: 48,
            autohide: true,
            extend_height: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskbarConfig {
    pub position: ShellPosition,
    pub panel_size: u32,
    pub intellihide: bool,
    pub group_apps: bool,
}

impl Default for TaskbarConfig {
    fn default() -> Self {
        Self {
            position: ShellPosition::Bottom,
            panel_size: 42,
            intellihide: false,
            group_apps: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct LauncherConfig {
    pub start_in_overview: bool,
    pub enable_hot_corners: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TrayGroupMode {
    #[default]
    Popup,
    Inline,
}

impl TrayGroupMode {
    pub const ALL: &'static [TrayGroupMode] = &[TrayGroupMode::Popup, TrayGroupMode::Inline];

    pub fn as_str(self) -> &'static str {
        match self {
            TrayGroupMode::Popup => "popup",
            TrayGroupMode::Inline => "inline",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TrayGroupMode::Popup => "Popup Drawer (Windows style)",
            TrayGroupMode::Inline => "Inline Expand / Collapse",
        }
    }
}

impl fmt::Display for TrayGroupMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TrayGroupMode {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "popup" | "drawer" => Ok(TrayGroupMode::Popup),
            "inline" | "collapse" | "expand" => Ok(TrayGroupMode::Inline),
            other => Err(LinomeError::InvalidValue {
                key: "shell.tray_group.mode".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrayGroupConfig {
    pub enabled: bool,
    pub mode: TrayGroupMode,
    pub pinned: Vec<String>,
    #[serde(default = "default_tray_drawer_padding")]
    pub drawer_padding: u32,
    #[serde(default = "default_tray_icon_padding")]
    pub icon_padding: u32,
    #[serde(default = "default_tray_drawer_columns")]
    pub drawer_columns: u32,
}

impl Default for TrayGroupConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: TrayGroupMode::Popup,
            pinned: Vec::new(),
            drawer_padding: DEFAULT_TRAY_DRAWER_PADDING,
            icon_padding: DEFAULT_TRAY_ICON_PADDING,
            drawer_columns: DEFAULT_TRAY_DRAWER_COLUMNS,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ShellConfig {
    pub layout: ShellLayout,
    pub style: ShellStyleConfig,
    pub panel: PanelConfig,
    pub dock: DockConfig,
    pub taskbar: TaskbarConfig,
    pub launcher: LauncherConfig,
    #[serde(default)]
    pub tray_group: TrayGroupConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DockExtension {
    DashToDock,
    UbuntuDock,
}

impl DockExtension {
    pub const ALL: &'static [DockExtension] = &[
        DockExtension::DashToDock,
        DockExtension::UbuntuDock,
    ];

    pub fn uuid(self) -> &'static str {
        match self {
            DockExtension::DashToDock => "dash-to-dock@micxgx.gmail.com",
            DockExtension::UbuntuDock => "ubuntu-dock@ubuntu.com",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DockExtension::DashToDock => "dash-to-dock",
            DockExtension::UbuntuDock => "ubuntu-dock",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ShellExtensionsAvailability {
    pub dock: bool,
    pub dock_extension: Option<DockExtension>,
    pub dash_to_panel: bool,
    pub user_theme: bool,
}


pub fn validate_shell_config(config: &ShellConfig) -> Result<()> {
    let base_theme = config.style.base_theme.trim();
    if !base_theme.is_empty() && !crate::appearance::discovery::is_safe_theme_name(base_theme) {
        return Err(LinomeError::Validation(format!(
            "invalid shell base_theme '{base_theme}': contains forbidden characters"
        )));
    }
    if !config.style.opacity.is_finite()
        || !(MIN_OPACITY..=MAX_OPACITY).contains(&config.style.opacity)
    {
        return Err(LinomeError::Validation(format!(
            "shell style opacity must be between {MIN_OPACITY:.2} and {MAX_OPACITY:.2}, got {}",
            config.style.opacity
        )));
    }
    if config.style.corner_radius > MAX_CORNER_RADIUS {
        return Err(LinomeError::Validation(format!(
            "shell corner radius must be between 0 and {MAX_CORNER_RADIUS}, got {}",
            config.style.corner_radius
        )));
    }
    if config.dock.position == ShellPosition::Top {
        return Err(LinomeError::Validation(
            "dock position cannot be TOP; choose LEFT, BOTTOM, or RIGHT".to_string(),
        ));
    }
    if !(MIN_DOCK_ICON_SIZE..=MAX_DOCK_ICON_SIZE).contains(&config.dock.icon_size) {
        return Err(LinomeError::Validation(format!(
            "dock icon size must be between {MIN_DOCK_ICON_SIZE} and {MAX_DOCK_ICON_SIZE}, got {}",
            config.dock.icon_size
        )));
    }
    if !(MIN_TASKBAR_SIZE..=MAX_TASKBAR_SIZE).contains(&config.taskbar.panel_size) {
        return Err(LinomeError::Validation(format!(
            "taskbar size must be between {MIN_TASKBAR_SIZE} and {MAX_TASKBAR_SIZE}, got {}",
            config.taskbar.panel_size
        )));
    }
    if config.tray_group.drawer_padding > MAX_TRAY_DRAWER_PADDING {
        return Err(LinomeError::Validation(format!(
            "tray drawer padding must be between 0 and {MAX_TRAY_DRAWER_PADDING}, got {}",
            config.tray_group.drawer_padding
        )));
    }
    if config.tray_group.icon_padding > MAX_TRAY_ICON_PADDING {
        return Err(LinomeError::Validation(format!(
            "tray icon padding must be between 0 and {MAX_TRAY_ICON_PADDING}, got {}",
            config.tray_group.icon_padding
        )));
    }
    if !(MIN_TRAY_DRAWER_COLUMNS..=MAX_TRAY_DRAWER_COLUMNS)
        .contains(&config.tray_group.drawer_columns)
    {
        return Err(LinomeError::Validation(format!(
            "tray drawer columns must be between {MIN_TRAY_DRAWER_COLUMNS} and {MAX_TRAY_DRAWER_COLUMNS}, got {}",
            config.tray_group.drawer_columns
        )));
    }
    Ok(())
}

