use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::{
    format_pinned_list, parse_pinned_list, ClockFormat, DockConfig, DockExtension,
    ExtensionSetupOutcome, LauncherConfig, LinomeService, PanelConfig, SetupReport, SetupStatus,
    ShellConfig, ShellExtensionsAvailability, ShellLayout, ShellPosition, ShellStyleConfig,
    TaskbarConfig, TrayGroupConfig, TrayGroupMode, DEFAULT_TRAY_DRAWER_COLUMNS,
    DEFAULT_TRAY_DRAWER_PADDING, DEFAULT_TRAY_ICON_PADDING, MAX_TRAY_DRAWER_COLUMNS,
    MAX_TRAY_DRAWER_PADDING, MAX_TRAY_ICON_PADDING, MIN_TRAY_DRAWER_COLUMNS,
};
use relm4::prelude::*;

const DEFAULT_SHELL_THEME_LABEL: &str = "Default (Adwaita)";

pub(super) fn build_shell_theme_options(discovered: &[String], current: &str) -> (Vec<String>, u32) {
    let mut options = Vec::with_capacity(discovered.len() + 2);
    options.push(DEFAULT_SHELL_THEME_LABEL.to_string());

    if !current.is_empty() && !discovered.iter().any(|t| t == current) {
        options.push(current.to_string());
    }
    options.extend(discovered.iter().cloned());

    let selected = if current.is_empty() {
        0
    } else {
        options
            .iter()
            .position(|t| t == current)
            .unwrap_or(0) as u32
    };
    (options, selected)
}

fn sync_combo_row(row: &adw::ComboRow, options: &[String], selected: u32) {
    let refs: Vec<&str> = options.iter().map(String::as_str).collect();
    row.set_model(Some(&gtk4::StringList::new(&refs)));
    row.set_selected(selected);
}

#[derive(Debug)]
pub enum ShellMsg {
    SetLayoutIndex(u32),
    SetStyleEnabled(bool),
    SetBaseThemeIndex(u32),
    SetOpacity(f64),
    SetCornerRadius(f64),
    SetClockFormatIndex(u32),
    SetClockDate(bool),
    SetClockSeconds(bool),
    SetBatteryPercentage(bool),
    SetDockPositionIndex(u32),
    SetDockIconSize(f64),
    SetDockAutohide(bool),
    SetDockExtend(bool),
    SetTaskbarPositionIndex(u32),
    SetTaskbarSize(f64),
    SetTaskbarIntellihide(bool),
    SetTaskbarGroupApps(bool),
    SetStartInOverview(bool),
    SetHotCorners(bool),
    SetTrayGroupEnabled(bool),
    SetTrayGroupModeIndex(u32),
    SetTrayPinnedText(String),
    SetTrayDrawerPadding(f64),
    SetTrayIconPadding(f64),
    SetTrayDrawerColumns(f64),
    RunExtensionSetup,
    Apply,
    Reload,
}

#[derive(Debug)]
pub enum ShellCmdOutput {
    SetupFinished(std::result::Result<SetupReport, String>),
}

pub struct ShellView {
    layout_index: u32,
    style_enabled: bool,
    base_theme: String,
    theme_options: Vec<String>,
    base_theme_index: u32,
    opacity: f64,
    corner_radius: u32,
    clock_format_index: u32,
    clock_show_date: bool,
    clock_show_seconds: bool,
    show_battery_percentage: bool,
    dock_position_index: u32,
    dock_icon_size: u32,
    dock_autohide: bool,
    dock_extend_height: bool,
    taskbar_position_index: u32,
    taskbar_size: u32,
    taskbar_intellihide: bool,
    taskbar_group_apps: bool,
    start_in_overview: bool,
    enable_hot_corners: bool,
    tray_group_enabled: bool,
    tray_group_mode_index: u32,
    tray_pinned_text: String,
    tray_drawer_padding: u32,
    tray_icon_padding: u32,
    tray_drawer_columns: u32,
    availability: ShellExtensionsAvailability,
    setup_status: SetupStatus,
    setup_running: bool,
    suppress_signals: Rc<Cell<bool>>,
}

impl ShellView {
    fn load_current(&mut self) {
        if let Ok(service) = LinomeService::system() {
            self.availability = service.shell_extensions_availability();
            self.setup_status = service.check_extension_setup();
            let discovered = service.list_shell_themes();

            if let Ok(cfg) = service.get_shell() {
                self.layout_index = ShellLayout::ALL
                    .iter()
                    .position(|l| *l == cfg.layout)
                    .unwrap_or(0) as u32;
                self.style_enabled = cfg.style.enabled;
                self.base_theme = cfg.style.base_theme.clone();
                let (opts, idx) = build_shell_theme_options(&discovered, &self.base_theme);
                self.theme_options = opts;
                self.base_theme_index = idx;
                self.opacity = cfg.style.opacity;
                self.corner_radius = cfg.style.corner_radius;

                self.clock_format_index = ClockFormat::ALL
                    .iter()
                    .position(|f| *f == cfg.panel.clock_format)
                    .unwrap_or(0) as u32;
                self.clock_show_date = cfg.panel.clock_show_date;
                self.clock_show_seconds = cfg.panel.clock_show_seconds;
                self.show_battery_percentage = cfg.panel.show_battery_percentage;

                self.dock_position_index = ShellPosition::DOCK_ALLOWED
                    .iter()
                    .position(|p| *p == cfg.dock.position)
                    .unwrap_or(1) as u32;
                self.dock_icon_size = cfg.dock.icon_size;
                self.dock_autohide = cfg.dock.autohide;
                self.dock_extend_height = cfg.dock.extend_height;

                self.taskbar_position_index = ShellPosition::ALL
                    .iter()
                    .position(|p| *p == cfg.taskbar.position)
                    .unwrap_or(1) as u32;
                self.taskbar_size = cfg.taskbar.panel_size;
                self.taskbar_intellihide = cfg.taskbar.intellihide;
                self.taskbar_group_apps = cfg.taskbar.group_apps;

                self.start_in_overview = cfg.launcher.start_in_overview;
                self.enable_hot_corners = cfg.launcher.enable_hot_corners;

                self.tray_group_enabled = cfg.tray_group.enabled;
                self.tray_group_mode_index = TrayGroupMode::ALL
                    .iter()
                    .position(|m| *m == cfg.tray_group.mode)
                    .unwrap_or(0) as u32;
                self.tray_pinned_text = format_pinned_list(&cfg.tray_group.pinned);
                self.tray_drawer_padding = cfg.tray_group.drawer_padding;
                self.tray_icon_padding = cfg.tray_group.icon_padding;
                self.tray_drawer_columns = cfg.tray_group.drawer_columns;
            } else {
                let (opts, idx) = build_shell_theme_options(&discovered, &self.base_theme);
                self.theme_options = opts;
                self.base_theme_index = idx;
            }
        }
    }

    fn sync_tab_visibility(&self, widgets: &ShellViewWidgets) {
        let is_taskbar = ShellLayout::ALL
            .get(self.layout_index as usize)
            .copied()
            .unwrap_or_default()
            == ShellLayout::Taskbar;
        if let Some(child) = widgets.shell_stack.child_by_name("dock") {
            widgets.shell_stack.page(&child).set_visible(!is_taskbar);
        }
        if let Some(child) = widgets.shell_stack.child_by_name("taskbar") {
            widgets.shell_stack.page(&child).set_visible(is_taskbar);
        }
        let visible = widgets.shell_stack.visible_child_name();
        let visible_name = visible.as_deref();
        if (is_taskbar && visible_name == Some("dock"))
            || (!is_taskbar && visible_name == Some("taskbar"))
        {
            widgets.shell_stack.set_visible_child_name("general");
        }
    }

    fn sync_widgets(&self, widgets: &ShellViewWidgets) {
        self.suppress_signals.set(true);

        if widgets.layout_row.selected() != self.layout_index {
            widgets.layout_row.set_selected(self.layout_index);
        }
        self.sync_tab_visibility(widgets);
        if widgets.style_enabled_row.is_active() != self.style_enabled {
            widgets.style_enabled_row.set_active(self.style_enabled);
        }
        sync_combo_row(
            &widgets.base_theme_row,
            &self.theme_options,
            self.base_theme_index,
        );
        if (widgets.opacity_row.value() - self.opacity).abs() > f64::EPSILON {
            widgets.opacity_row.set_value(self.opacity);
        }
        if (widgets.corner_radius_row.value() - self.corner_radius as f64).abs() > f64::EPSILON {
            widgets
                .corner_radius_row
                .set_value(self.corner_radius as f64);
        }

        if widgets.clock_format_row.selected() != self.clock_format_index {
            widgets
                .clock_format_row
                .set_selected(self.clock_format_index);
        }
        if widgets.clock_date_row.is_active() != self.clock_show_date {
            widgets.clock_date_row.set_active(self.clock_show_date);
        }
        if widgets.clock_seconds_row.is_active() != self.clock_show_seconds {
            widgets
                .clock_seconds_row
                .set_active(self.clock_show_seconds);
        }
        if widgets.battery_pct_row.is_active() != self.show_battery_percentage {
            widgets
                .battery_pct_row
                .set_active(self.show_battery_percentage);
        }

        if widgets.dock_position_row.selected() != self.dock_position_index {
            widgets
                .dock_position_row
                .set_selected(self.dock_position_index);
        }
        if (widgets.dock_icon_size_row.value() - self.dock_icon_size as f64).abs() > f64::EPSILON {
            widgets
                .dock_icon_size_row
                .set_value(self.dock_icon_size as f64);
        }
        if widgets.dock_autohide_row.is_active() != self.dock_autohide {
            widgets.dock_autohide_row.set_active(self.dock_autohide);
        }
        if widgets.dock_extend_row.is_active() != self.dock_extend_height {
            widgets.dock_extend_row.set_active(self.dock_extend_height);
        }

        if widgets.taskbar_position_row.selected() != self.taskbar_position_index {
            widgets
                .taskbar_position_row
                .set_selected(self.taskbar_position_index);
        }
        if (widgets.taskbar_size_row.value() - self.taskbar_size as f64).abs() > f64::EPSILON {
            widgets.taskbar_size_row.set_value(self.taskbar_size as f64);
        }
        if widgets.taskbar_intellihide_row.is_active() != self.taskbar_intellihide {
            widgets
                .taskbar_intellihide_row
                .set_active(self.taskbar_intellihide);
        }
        if widgets.taskbar_group_apps_row.is_active() != self.taskbar_group_apps {
            widgets
                .taskbar_group_apps_row
                .set_active(self.taskbar_group_apps);
        }

        if widgets.start_in_overview_row.is_active() != self.start_in_overview {
            widgets
                .start_in_overview_row
                .set_active(self.start_in_overview);
        }
        if widgets.hot_corners_row.is_active() != self.enable_hot_corners {
            widgets.hot_corners_row.set_active(self.enable_hot_corners);
        }

        if widgets.tray_group_enabled_row.is_active() != self.tray_group_enabled {
            widgets
                .tray_group_enabled_row
                .set_active(self.tray_group_enabled);
        }
        if widgets.tray_group_mode_row.selected() != self.tray_group_mode_index {
            widgets
                .tray_group_mode_row
                .set_selected(self.tray_group_mode_index);
        }
        if widgets.tray_pinned_row.text() != self.tray_pinned_text.as_str() {
            widgets.tray_pinned_row.set_text(&self.tray_pinned_text);
        }
        if (widgets.tray_drawer_padding_row.value() - self.tray_drawer_padding as f64).abs()
            > f64::EPSILON
        {
            widgets
                .tray_drawer_padding_row
                .set_value(self.tray_drawer_padding as f64);
        }
        if (widgets.tray_icon_padding_row.value() - self.tray_icon_padding as f64).abs()
            > f64::EPSILON
        {
            widgets
                .tray_icon_padding_row
                .set_value(self.tray_icon_padding as f64);
        }
        if (widgets.tray_drawer_columns_row.value() - self.tray_drawer_columns as f64).abs()
            > f64::EPSILON
        {
            widgets
                .tray_drawer_columns_row
                .set_value(self.tray_drawer_columns as f64);
        }

        self.suppress_signals.set(false);
    }

    fn to_config(&self) -> ShellConfig {
        ShellConfig {
            layout: ShellLayout::ALL
                .get(self.layout_index as usize)
                .copied()
                .unwrap_or_default(),
            style: ShellStyleConfig {
                enabled: self.style_enabled,
                base_theme: self.base_theme.clone(),
                opacity: (self.opacity * 100.0).round() / 100.0,
                corner_radius: self.corner_radius,
            },
            panel: PanelConfig {
                clock_format: ClockFormat::ALL
                    .get(self.clock_format_index as usize)
                    .copied()
                    .unwrap_or_default(),
                clock_show_date: self.clock_show_date,
                clock_show_seconds: self.clock_show_seconds,
                show_battery_percentage: self.show_battery_percentage,
            },
            dock: DockConfig {
                position: ShellPosition::DOCK_ALLOWED
                    .get(self.dock_position_index as usize)
                    .copied()
                    .unwrap_or(ShellPosition::Bottom),
                icon_size: self.dock_icon_size,
                autohide: self.dock_autohide,
                extend_height: self.dock_extend_height,
            },
            taskbar: TaskbarConfig {
                position: ShellPosition::ALL
                    .get(self.taskbar_position_index as usize)
                    .copied()
                    .unwrap_or(ShellPosition::Bottom),
                panel_size: self.taskbar_size,
                intellihide: self.taskbar_intellihide,
                group_apps: self.taskbar_group_apps,
            },
            launcher: LauncherConfig {
                start_in_overview: self.start_in_overview,
                enable_hot_corners: self.enable_hot_corners,
            },
            tray_group: TrayGroupConfig {
                enabled: self.tray_group_enabled,
                mode: TrayGroupMode::ALL
                    .get(self.tray_group_mode_index as usize)
                    .copied()
                    .unwrap_or_default(),
                pinned: parse_pinned_list(&self.tray_pinned_text),
                drawer_padding: self.tray_drawer_padding,
                icon_padding: self.tray_icon_padding,
                drawer_columns: self.tray_drawer_columns,
            },
        }
    }
}

#[relm4::component(pub)]
impl Component for ShellView {
    type Init = ();
    type Input = ShellMsg;
    type Output = String;
    type CommandOutput = ShellCmdOutput;

    view! {
        gtk4::Box {
            set_orientation: gtk4::Orientation::Vertical,

            gtk4::Box {
                set_orientation: gtk4::Orientation::Horizontal,
                set_halign: gtk4::Align::Center,
                set_margin_top: 8,
                set_margin_bottom: 8,
                set_margin_start: 12,
                set_margin_end: 12,

                #[name = "view_switcher"]
                adw::ViewSwitcher {
                    set_policy: adw::ViewSwitcherPolicy::Wide,
                }
            },

            gtk4::Separator {
                set_orientation: gtk4::Orientation::Horizontal,
            },

            #[name = "shell_stack"]
            adw::ViewStack {
                set_vexpand: true,

                add_titled_with_icon[Some("general"), "General", "preferences-desktop-display-symbolic"] = &adw::PreferencesPage {
                    adw::PreferencesGroup {
                        set_title: "GNOME Extensions",

                        #[name = "setup_row"]
                        adw::ActionRow {
                            #[watch]
                            set_title: if model.setup_status.all_installed {
                                "All extensions installed"
                            } else {
                                "Missing GNOME extensions"
                            },
                            #[watch]
                            set_subtitle: &if model.setup_status.all_installed {
                                "AppIndicator, User Themes, Dash to Dock, and Dash to Panel are ready.".to_string()
                            } else {
                                let missing = model.setup_status.missing_names();
                                if missing.is_empty() {
                                    "Click Setup Extensions to configure required GNOME extensions.".to_string()
                                } else {
                                    format!("Missing: {}", missing.join(", "))
                                }
                            },

                            #[name = "setup_button"]
                            add_suffix = &gtk4::Button {
                                set_valign: gtk4::Align::Center,
                                #[watch]
                                set_label: if model.setup_running {
                                    "Installing..."
                                } else if model.setup_status.all_installed {
                                    "Re-check"
                                } else {
                                    "Setup Extensions"
                                },
                                #[watch]
                                set_sensitive: !model.setup_running,
                                connect_clicked => ShellMsg::RunExtensionSetup,
                            },
                        },
                    },

                    adw::PreferencesGroup {
                        set_title: "Shell Layout",
                        set_description: Some("Switch between Panel + Dock (dash-to-dock / ubuntu-dock) and Taskbar (dash-to-panel)."),

                        #[name = "layout_row"]
                        adw::ComboRow {
                            set_title: "Active layout",
                            set_model: Some(&gtk4::StringList::new(&["Panel + Dock", "Taskbar (Dash-to-Panel)"])),
                            set_selected: model.layout_index,
                        },
                    },

                    adw::PreferencesGroup {
                        set_title: "Global Shell Style",
                        #[watch]
                        set_description: Some(if model.availability.user_theme {
                            "Applies opacity and corner radius to Panel, Taskbar, Dock, App Launcher, Quick Settings, and Notifications."
                        } else {
                            "Requires user-theme extension for live CSS overlay styling."
                        }),

                        #[name = "style_enabled_row"]
                        adw::SwitchRow {
                            set_title: "Enable custom shell style",
                            set_subtitle: "Generates managed Linome-Shell overlay theme",
                            set_active: model.style_enabled,
                        },
                        #[name = "base_theme_row"]
                        adw::ComboRow {
                            set_title: "Base shell theme",
                            set_expression: Some(gtk4::PropertyExpression::new(
                                gtk4::StringObject::static_type(),
                                gtk4::Expression::NONE,
                                "string",
                            )),
                        },
                        #[name = "opacity_row"]
                        adw::SpinRow {
                            set_title: "Opacity",
                            set_digits: 2,
                            #[wrap(Some)]
                            set_adjustment = &gtk4::Adjustment::new(0.85, 0.20, 1.00, 0.05, 0.10, 0.0),
                            set_value: model.opacity,
                        },
                        #[name = "corner_radius_row"]
                        adw::SpinRow {
                            set_title: "Corner radius (px)",
                            set_digits: 0,
                            #[wrap(Some)]
                            set_adjustment = &gtk4::Adjustment::new(12.0, 0.0, 28.0, 1.0, 4.0, 0.0),
                            set_value: model.corner_radius as f64,
                        },
                    },

                    adw::PreferencesGroup {
                        gtk4::Button {
                            set_label: "Apply Shell Settings",
                            add_css_class: "suggested-action",
                            add_css_class: "pill",
                            set_halign: gtk4::Align::End,
                            connect_clicked => ShellMsg::Apply,
                        }
                    },
                },

                add_titled_with_icon[Some("panel"), "Panel", "preferences-system-time-symbolic"] = &adw::PreferencesPage {
                    adw::PreferencesGroup {
                        set_title: "Panel",

                        #[name = "clock_format_row"]
                        adw::ComboRow {
                            set_title: "Clock format",
                            set_model: Some(&gtk4::StringList::new(&["24h", "12h"])),
                            set_selected: model.clock_format_index,
                        },
                        #[name = "clock_date_row"]
                        adw::SwitchRow {
                            set_title: "Show date in clock",
                            set_active: model.clock_show_date,
                        },
                        #[name = "clock_seconds_row"]
                        adw::SwitchRow {
                            set_title: "Show seconds in clock",
                            set_active: model.clock_show_seconds,
                        },
                        #[name = "battery_pct_row"]
                        adw::SwitchRow {
                            set_title: "Show battery percentage",
                            set_active: model.show_battery_percentage,
                        },
                    },

                    adw::PreferencesGroup {
                        set_title: "System Tray Group",
                        set_description: Some("Group AppIndicator and background tray icons next to WiFi, volume, and power."),

                        #[name = "tray_group_enabled_row"]
                        adw::SwitchRow {
                            set_title: "Group system tray icons",
                            set_subtitle: "Uses bundled linome-tray-group GNOME Shell extension",
                            set_active: model.tray_group_enabled,
                        },
                        #[name = "tray_group_mode_row"]
                        adw::ComboRow {
                            set_title: "Group style",
                            set_model: Some(&gtk4::StringList::new(&[
                                "Popup Drawer (Windows style)",
                                "Inline Expand / Collapse",
                            ])),
                            set_selected: model.tray_group_mode_index,
                        },
                        #[name = "tray_pinned_row"]
                        adw::EntryRow {
                            set_title: "Pinned icons (comma-separated, e.g. slack, claude)",
                            set_text: &model.tray_pinned_text,
                        },
                        #[name = "tray_drawer_padding_row"]
                        adw::SpinRow {
                            set_title: "Drawer padding (px)",
                            set_digits: 0,
                            #[wrap(Some)]
                            set_adjustment = &gtk4::Adjustment::new(
                                DEFAULT_TRAY_DRAWER_PADDING as f64,
                                0.0,
                                MAX_TRAY_DRAWER_PADDING as f64,
                                1.0,
                                2.0,
                                0.0,
                            ),
                            set_value: model.tray_drawer_padding as f64,
                        },
                        #[name = "tray_icon_padding_row"]
                        adw::SpinRow {
                            set_title: "App icon padding (px)",
                            set_digits: 0,
                            #[wrap(Some)]
                            set_adjustment = &gtk4::Adjustment::new(
                                DEFAULT_TRAY_ICON_PADDING as f64,
                                0.0,
                                MAX_TRAY_ICON_PADDING as f64,
                                1.0,
                                2.0,
                                0.0,
                            ),
                            set_value: model.tray_icon_padding as f64,
                        },
                        #[name = "tray_drawer_columns_row"]
                        adw::SpinRow {
                            set_title: "Max icons per row",
                            set_digits: 0,
                            #[wrap(Some)]
                            set_adjustment = &gtk4::Adjustment::new(
                                DEFAULT_TRAY_DRAWER_COLUMNS as f64,
                                MIN_TRAY_DRAWER_COLUMNS as f64,
                                MAX_TRAY_DRAWER_COLUMNS as f64,
                                1.0,
                                1.0,
                                0.0,
                            ),
                            set_value: model.tray_drawer_columns as f64,
                        },
                    },

                    adw::PreferencesGroup {
                        gtk4::Button {
                            set_label: "Apply Shell Settings",
                            add_css_class: "suggested-action",
                            add_css_class: "pill",
                            set_halign: gtk4::Align::End,
                            connect_clicked => ShellMsg::Apply,
                        }
                    },
                },

                add_titled_with_icon[Some("dock"), "Dock", "view-grid-symbolic"] = &adw::PreferencesPage {
                    adw::PreferencesGroup {
                        set_title: "Dock",
                        #[watch]
                        set_description: Some(match model.availability.dock_extension {
                            Some(DockExtension::DashToDock) => "Configured via dash-to-dock.",
                            Some(DockExtension::UbuntuDock) => "Configured via ubuntu-dock.",
                            None => "No supported dock extension (dash-to-dock or ubuntu-dock) is installed.",
                        }),

                        #[name = "dock_position_row"]
                        adw::ComboRow {
                            set_title: "Dock position",
                            set_model: Some(&gtk4::StringList::new(&["Left", "Bottom", "Right"])),
                            #[watch]
                            set_sensitive: model.availability.dock,
                            set_selected: model.dock_position_index,
                        },
                        #[name = "dock_icon_size_row"]
                        adw::SpinRow {
                            set_title: "Icon size (px)",
                            set_digits: 0,
                            #[watch]
                            set_sensitive: model.availability.dock,
                            #[wrap(Some)]
                            set_adjustment = &gtk4::Adjustment::new(48.0, 16.0, 64.0, 2.0, 8.0, 0.0),
                            set_value: model.dock_icon_size as f64,
                        },
                        #[name = "dock_autohide_row"]
                        adw::SwitchRow {
                            set_title: "Auto-hide dock",
                            #[watch]
                            set_sensitive: model.availability.dock,
                            set_active: model.dock_autohide,
                        },
                        #[name = "dock_extend_row"]
                        adw::SwitchRow {
                            set_title: "Extend to screen edge",
                            #[watch]
                            set_sensitive: model.availability.dock,
                            set_active: model.dock_extend_height,
                        },
                    },

                    adw::PreferencesGroup {
                        gtk4::Button {
                            set_label: "Apply Shell Settings",
                            add_css_class: "suggested-action",
                            add_css_class: "pill",
                            set_halign: gtk4::Align::End,
                            connect_clicked => ShellMsg::Apply,
                        }
                    },
                },

                add_titled_with_icon[Some("taskbar"), "Taskbar", "view-list-symbolic"] = &adw::PreferencesPage {
                    adw::PreferencesGroup {
                        set_title: "Taskbar",
                        #[watch]
                        set_description: Some(if model.availability.dash_to_panel {
                            "Configured via dash-to-panel."
                        } else {
                            "dash-to-panel extension is not installed."
                        }),

                        #[name = "taskbar_position_row"]
                        adw::ComboRow {
                            set_title: "Taskbar position",
                            set_model: Some(&gtk4::StringList::new(&["Top", "Bottom", "Left", "Right"])),
                            set_selected: model.taskbar_position_index,
                        },
                        #[name = "taskbar_size_row"]
                        adw::SpinRow {
                            set_title: "Panel height (px)",
                            set_digits: 0,
                            #[wrap(Some)]
                            set_adjustment = &gtk4::Adjustment::new(42.0, 24.0, 96.0, 2.0, 8.0, 0.0),
                            set_value: model.taskbar_size as f64,
                        },
                        #[name = "taskbar_intellihide_row"]
                        adw::SwitchRow {
                            set_title: "Intellihide taskbar",
                            set_active: model.taskbar_intellihide,
                        },
                        #[name = "taskbar_group_apps_row"]
                        adw::SwitchRow {
                            set_title: "Group app windows",
                            set_active: model.taskbar_group_apps,
                        },
                    },

                    adw::PreferencesGroup {
                        gtk4::Button {
                            set_label: "Apply Shell Settings",
                            add_css_class: "suggested-action",
                            add_css_class: "pill",
                            set_halign: gtk4::Align::End,
                            connect_clicked => ShellMsg::Apply,
                        }
                    },
                },

                add_titled_with_icon[Some("launcher"), "Launcher", "system-search-symbolic"] = &adw::PreferencesPage {
                    adw::PreferencesGroup {
                        set_title: "App Launcher & Overview",

                        #[name = "start_in_overview_row"]
                        adw::SwitchRow {
                            set_title: "Start session in overview",
                            set_active: model.start_in_overview,
                        },
                        #[name = "hot_corners_row"]
                        adw::SwitchRow {
                            set_title: "Enable hot corners",
                            set_active: model.enable_hot_corners,
                        },
                    },

                    adw::PreferencesGroup {
                        gtk4::Button {
                            set_label: "Apply Shell Settings",
                            add_css_class: "suggested-action",
                            add_css_class: "pill",
                            set_halign: gtk4::Align::End,
                            connect_clicked => ShellMsg::Apply,
                        }
                    },
                },
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = ShellView {
            layout_index: 0,
            style_enabled: false,
            base_theme: String::new(),
            theme_options: vec![DEFAULT_SHELL_THEME_LABEL.to_string()],
            base_theme_index: 0,
            opacity: 0.85,
            corner_radius: 12,
            clock_format_index: 0,
            clock_show_date: true,
            clock_show_seconds: false,
            show_battery_percentage: false,
            dock_position_index: 1,
            dock_icon_size: 48,
            dock_autohide: true,
            dock_extend_height: false,
            taskbar_position_index: 1,
            taskbar_size: 42,
            taskbar_intellihide: false,
            taskbar_group_apps: true,
            start_in_overview: false,
            enable_hot_corners: false,
            tray_group_enabled: false,
            tray_group_mode_index: 0,
            tray_pinned_text: String::new(),
            tray_drawer_padding: DEFAULT_TRAY_DRAWER_PADDING,
            tray_icon_padding: DEFAULT_TRAY_ICON_PADDING,
            tray_drawer_columns: DEFAULT_TRAY_DRAWER_COLUMNS,
            availability: ShellExtensionsAvailability::default(),
            setup_status: SetupStatus::default(),
            setup_running: false,
            suppress_signals: Rc::new(Cell::new(false)),
        };
        model.load_current();
        let widgets = view_output!();
        widgets.view_switcher.set_stack(Some(&widgets.shell_stack));
        model.sync_widgets(&widgets);
        if model.setup_status.all_installed {
            widgets.setup_button.remove_css_class("suggested-action");
        } else {
            widgets.setup_button.add_css_class("suggested-action");
        }

        let wire_combo = |row: &adw::ComboRow,
                          suppress: &Rc<Cell<bool>>,
                          sender: &ComponentSender<Self>,
                          make_msg: fn(u32) -> ShellMsg| {
            let sup = suppress.clone();
            let s = sender.clone();
            row.connect_selected_notify(move |r| {
                if !sup.get() {
                    s.input(make_msg(r.selected()));
                }
            });
        };
        let wire_switch = |row: &adw::SwitchRow,
                           suppress: &Rc<Cell<bool>>,
                           sender: &ComponentSender<Self>,
                           make_msg: fn(bool) -> ShellMsg| {
            let sup = suppress.clone();
            let s = sender.clone();
            row.connect_active_notify(move |r| {
                if !sup.get() {
                    s.input(make_msg(r.is_active()));
                }
            });
        };
        let wire_spin = |row: &adw::SpinRow,
                         suppress: &Rc<Cell<bool>>,
                         sender: &ComponentSender<Self>,
                         make_msg: fn(f64) -> ShellMsg| {
            let sup = suppress.clone();
            let s = sender.clone();
            row.connect_value_notify(move |r| {
                if !sup.get() {
                    s.input(make_msg(r.value()));
                }
            });
        };

        let sup = &model.suppress_signals;
        wire_combo(&widgets.layout_row, sup, &sender, ShellMsg::SetLayoutIndex);
        wire_switch(
            &widgets.style_enabled_row,
            sup,
            &sender,
            ShellMsg::SetStyleEnabled,
        );
        wire_combo(
            &widgets.base_theme_row,
            sup,
            &sender,
            ShellMsg::SetBaseThemeIndex,
        );
        wire_spin(&widgets.opacity_row, sup, &sender, ShellMsg::SetOpacity);
        wire_spin(
            &widgets.corner_radius_row,
            sup,
            &sender,
            ShellMsg::SetCornerRadius,
        );

        wire_combo(
            &widgets.clock_format_row,
            sup,
            &sender,
            ShellMsg::SetClockFormatIndex,
        );
        wire_switch(&widgets.clock_date_row, sup, &sender, ShellMsg::SetClockDate);
        wire_switch(
            &widgets.clock_seconds_row,
            sup,
            &sender,
            ShellMsg::SetClockSeconds,
        );
        wire_switch(
            &widgets.battery_pct_row,
            sup,
            &sender,
            ShellMsg::SetBatteryPercentage,
        );

        wire_combo(
            &widgets.dock_position_row,
            sup,
            &sender,
            ShellMsg::SetDockPositionIndex,
        );
        wire_spin(
            &widgets.dock_icon_size_row,
            sup,
            &sender,
            ShellMsg::SetDockIconSize,
        );
        wire_switch(
            &widgets.dock_autohide_row,
            sup,
            &sender,
            ShellMsg::SetDockAutohide,
        );
        wire_switch(
            &widgets.dock_extend_row,
            sup,
            &sender,
            ShellMsg::SetDockExtend,
        );

        wire_combo(
            &widgets.taskbar_position_row,
            sup,
            &sender,
            ShellMsg::SetTaskbarPositionIndex,
        );
        wire_spin(
            &widgets.taskbar_size_row,
            sup,
            &sender,
            ShellMsg::SetTaskbarSize,
        );
        wire_switch(
            &widgets.taskbar_intellihide_row,
            sup,
            &sender,
            ShellMsg::SetTaskbarIntellihide,
        );
        wire_switch(
            &widgets.taskbar_group_apps_row,
            sup,
            &sender,
            ShellMsg::SetTaskbarGroupApps,
        );

        wire_switch(
            &widgets.start_in_overview_row,
            sup,
            &sender,
            ShellMsg::SetStartInOverview,
        );
        wire_switch(
            &widgets.hot_corners_row,
            sup,
            &sender,
            ShellMsg::SetHotCorners,
        );

        wire_switch(
            &widgets.tray_group_enabled_row,
            sup,
            &sender,
            ShellMsg::SetTrayGroupEnabled,
        );
        wire_combo(
            &widgets.tray_group_mode_row,
            sup,
            &sender,
            ShellMsg::SetTrayGroupModeIndex,
        );
        {
            let sup = sup.clone();
            let s = sender.clone();
            widgets.tray_pinned_row.connect_changed(move |entry| {
                if !sup.get() {
                    s.input(ShellMsg::SetTrayPinnedText(entry.text().to_string()));
                }
            });
        }
        wire_spin(
            &widgets.tray_drawer_padding_row,
            sup,
            &sender,
            ShellMsg::SetTrayDrawerPadding,
        );
        wire_spin(
            &widgets.tray_icon_padding_row,
            sup,
            &sender,
            ShellMsg::SetTrayIconPadding,
        );
        wire_spin(
            &widgets.tray_drawer_columns_row,
            sup,
            &sender,
            ShellMsg::SetTrayDrawerColumns,
        );

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match msg {
            ShellMsg::SetLayoutIndex(i) => {
                self.layout_index = i;
                self.sync_tab_visibility(widgets);
            }
            ShellMsg::SetStyleEnabled(v) => self.style_enabled = v,
            ShellMsg::SetBaseThemeIndex(i) => {
                self.base_theme_index = i;
                self.base_theme = match self.theme_options.get(i as usize) {
                    Some(name) if name != DEFAULT_SHELL_THEME_LABEL => name.clone(),
                    _ => String::new(),
                };
            }
            ShellMsg::SetOpacity(v) => self.opacity = v,
            ShellMsg::SetCornerRadius(v) => self.corner_radius = v.round().max(0.0) as u32,
            ShellMsg::SetClockFormatIndex(i) => self.clock_format_index = i,
            ShellMsg::SetClockDate(v) => self.clock_show_date = v,
            ShellMsg::SetClockSeconds(v) => self.clock_show_seconds = v,
            ShellMsg::SetBatteryPercentage(v) => self.show_battery_percentage = v,
            ShellMsg::SetDockPositionIndex(i) => self.dock_position_index = i,
            ShellMsg::SetDockIconSize(v) => self.dock_icon_size = v.round().max(16.0) as u32,
            ShellMsg::SetDockAutohide(v) => self.dock_autohide = v,
            ShellMsg::SetDockExtend(v) => self.dock_extend_height = v,
            ShellMsg::SetTaskbarPositionIndex(i) => self.taskbar_position_index = i,
            ShellMsg::SetTaskbarSize(v) => self.taskbar_size = v.round().max(24.0) as u32,
            ShellMsg::SetTaskbarIntellihide(v) => self.taskbar_intellihide = v,
            ShellMsg::SetTaskbarGroupApps(v) => self.taskbar_group_apps = v,
            ShellMsg::SetStartInOverview(v) => self.start_in_overview = v,
            ShellMsg::SetHotCorners(v) => self.enable_hot_corners = v,
            ShellMsg::SetTrayGroupEnabled(v) => self.tray_group_enabled = v,
            ShellMsg::SetTrayGroupModeIndex(i) => self.tray_group_mode_index = i,
            ShellMsg::SetTrayPinnedText(v) => self.tray_pinned_text = v,
            ShellMsg::SetTrayDrawerPadding(v) => {
                self.tray_drawer_padding =
                    v.round().clamp(0.0, MAX_TRAY_DRAWER_PADDING as f64) as u32;
            }
            ShellMsg::SetTrayIconPadding(v) => {
                self.tray_icon_padding =
                    v.round().clamp(0.0, MAX_TRAY_ICON_PADDING as f64) as u32;
            }
            ShellMsg::SetTrayDrawerColumns(v) => {
                self.tray_drawer_columns = v
                    .round()
                    .clamp(MIN_TRAY_DRAWER_COLUMNS as f64, MAX_TRAY_DRAWER_COLUMNS as f64)
                    as u32;
            }
            ShellMsg::RunExtensionSetup => {
                if self.setup_running {
                    return;
                }
                self.setup_running = true;
                sender.spawn_oneshot_command(move || {
                    ShellCmdOutput::SetupFinished(
                        LinomeService::system()
                            .and_then(|s| s.run_extension_setup())
                            .map_err(|e| e.to_string()),
                    )
                });
            }
            ShellMsg::Reload => {
                self.load_current();
                self.sync_widgets(widgets);
                if self.setup_status.all_installed {
                    widgets.setup_button.remove_css_class("suggested-action");
                } else {
                    widgets.setup_button.add_css_class("suggested-action");
                }
            }
            ShellMsg::Apply => {
                let cfg = self.to_config();
                match LinomeService::system().and_then(|s| {
                    s.set_shell(&cfg)?;
                    Ok(s.tray_group_needs_relogin(&cfg))
                }) {
                    Ok(true) => {
                        let _ = sender.output(
                            "Shell updated — log out and back in once to activate System Tray Group"
                                .to_string(),
                        );
                    }
                    Ok(false) => {
                        let _ = sender.output("Shell settings updated".to_string());
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to update shell settings: {e}"));
                    }
                }
            }
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ShellCmdOutput::SetupFinished(Ok(report)) => {
                self.setup_running = false;
                self.setup_status = report.status;
                self.load_current();
                self.sync_widgets(widgets);
                if self.setup_status.all_installed {
                    widgets.setup_button.remove_css_class("suggested-action");
                } else {
                    widgets.setup_button.add_css_class("suggested-action");
                }
                let failed: Vec<&str> = report
                    .results
                    .iter()
                    .filter(|r| r.outcome == ExtensionSetupOutcome::Failed)
                    .map(|r| r.name.as_str())
                    .collect();
                if !failed.is_empty() {
                    let _ = sender.output(format!(
                        "Extension setup completed with errors: {}",
                        failed.join(", ")
                    ));
                } else if report.needs_relogin {
                    let _ = sender.output(
                        "GNOME extensions configured. Log out and back in on Wayland for newly installed extensions."
                            .to_string(),
                    );
                } else {
                    let _ = sender.output("All GNOME extensions are installed and ready.".to_string());
                }
            }
            ShellCmdOutput::SetupFinished(Err(e)) => {
                self.setup_running = false;
                let _ = sender.output(format!("Extension setup failed: {e}"));
            }
        }
        self.update_view(widgets, sender);
    }
}
