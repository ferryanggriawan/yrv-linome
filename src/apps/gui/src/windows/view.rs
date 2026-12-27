use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::{
    ButtonPlacement, FocusMode, LinomeService, TitlebarAction, WindowActionKey, WindowsConfig,
};
use relm4::prelude::*;

pub(super) fn build_titlebar_action_options(
    current: &TitlebarAction,
) -> (Vec<TitlebarAction>, u32) {
    let mut options = TitlebarAction::ALL.to_vec();
    if let Some(pos) = options.iter().position(|a| a == current) {
        return (options, pos as u32);
    }
    options.push(current.clone());
    let idx = (options.len() - 1) as u32;
    (options, idx)
}

pub(super) fn build_action_key_options(current: &WindowActionKey) -> (Vec<WindowActionKey>, u32) {
    let mut options = WindowActionKey::ALL.to_vec();
    if let Some(pos) = options.iter().position(|k| k == current) {
        return (options, pos as u32);
    }
    options.push(current.clone());
    let idx = (options.len() - 1) as u32;
    (options, idx)
}

pub(super) fn focus_mode_index(mode: FocusMode) -> u32 {
    FocusMode::ALL
        .iter()
        .position(|m| *m == mode)
        .unwrap_or(0) as u32
}

pub(super) fn focus_mode_from_index(idx: u32) -> FocusMode {
    FocusMode::ALL
        .get(idx as usize)
        .copied()
        .unwrap_or(FocusMode::Click)
}

fn sync_combo_row(row: &adw::ComboRow, labels: &[&str], selected: u32) {
    row.set_model(Some(&gtk4::StringList::new(labels)));
    row.set_selected(selected);
}

#[derive(Debug)]
pub enum WindowsMsg {
    SetDoubleClick(u32),
    SetMiddleClick(u32),
    SetSecondaryClick(u32),
    SetMaximizeButton(bool),
    SetMinimizeButton(bool),
    SetPlacement(ButtonPlacement),
    SetAttachModalDialogs(bool),
    SetCenterNewWindows(bool),
    SetActionKey(u32),
    SetResizeWithSecondaryClick(bool),
    SetFocusMode(u32),
    SetAutoRaise(bool),
    Reset,
    Reload,
}

pub struct WindowsView {
    pub(super) config: WindowsConfig,
    double_click_options: Vec<TitlebarAction>,
    middle_click_options: Vec<TitlebarAction>,
    secondary_click_options: Vec<TitlebarAction>,
    action_key_options: Vec<WindowActionKey>,
    suppress_signals: Rc<Cell<bool>>,
}

impl WindowsView {
    fn load_current(&mut self) -> Result<(), String> {
        let service = LinomeService::system().map_err(|e| e.to_string())?;
        self.config = service.get_windows().map_err(|e| e.to_string())?;
        Ok(())
    }

    fn apply_result(
        &mut self,
        result: linome_core::Result<()>,
        prev: WindowsConfig,
        widgets: &WindowsViewWidgets,
        sender: &ComponentSender<Self>,
    ) {
        if let Err(e) = result {
            let _ = sender.output(format!("Failed to update window settings: {e}"));
            if self.load_current().is_err() {
                self.config = prev;
            }
            self.sync_widgets(widgets);
        }
    }

    fn sync_widgets(&mut self, widgets: &WindowsViewWidgets) {
        self.suppress_signals.set(true);

        let (dc_opts, dc_idx) = build_titlebar_action_options(&self.config.double_click_action);
        let dc_labels: Vec<&str> = dc_opts.iter().map(|a| a.label()).collect();
        sync_combo_row(&widgets.double_click_row, &dc_labels, dc_idx);
        self.double_click_options = dc_opts;

        let (mc_opts, mc_idx) = build_titlebar_action_options(&self.config.middle_click_action);
        let mc_labels: Vec<&str> = mc_opts.iter().map(|a| a.label()).collect();
        sync_combo_row(&widgets.middle_click_row, &mc_labels, mc_idx);
        self.middle_click_options = mc_opts;

        let (sc_opts, sc_idx) = build_titlebar_action_options(&self.config.secondary_click_action);
        let sc_labels: Vec<&str> = sc_opts.iter().map(|a| a.label()).collect();
        sync_combo_row(&widgets.secondary_click_row, &sc_labels, sc_idx);
        self.secondary_click_options = sc_opts;

        if widgets.maximize_button_row.is_active() != self.config.show_maximize_button {
            widgets
                .maximize_button_row
                .set_active(self.config.show_maximize_button);
        }
        if widgets.minimize_button_row.is_active() != self.config.show_minimize_button {
            widgets
                .minimize_button_row
                .set_active(self.config.show_minimize_button);
        }

        let is_left = self.config.button_placement == ButtonPlacement::Left;
        if widgets.placement_left_btn.is_active() != is_left {
            widgets.placement_left_btn.set_active(is_left);
        }
        if widgets.placement_right_btn.is_active() == is_left {
            widgets.placement_right_btn.set_active(!is_left);
        }

        if widgets.attach_modal_row.is_active() != self.config.attach_modal_dialogs {
            widgets
                .attach_modal_row
                .set_active(self.config.attach_modal_dialogs);
        }
        if widgets.center_new_row.is_active() != self.config.center_new_windows {
            widgets
                .center_new_row
                .set_active(self.config.center_new_windows);
        }

        let (key_opts, key_idx) = build_action_key_options(&self.config.action_key);
        let key_labels: Vec<&str> = key_opts.iter().map(|k| k.label()).collect();
        sync_combo_row(&widgets.action_key_row, &key_labels, key_idx);
        self.action_key_options = key_opts;
        if widgets.resize_right_row.is_active() != self.config.resize_with_secondary_click {
            widgets
                .resize_right_row
                .set_active(self.config.resize_with_secondary_click);
        }

        let focus_idx = focus_mode_index(self.config.focus_mode);
        if widgets.focus_mode_row.selected() != focus_idx {
            widgets.focus_mode_row.set_selected(focus_idx);
        }
        widgets
            .focus_mode_row
            .set_subtitle(self.config.focus_mode.subtitle());
        widgets
            .auto_raise_row
            .set_sensitive(self.config.focus_mode != FocusMode::Click);
        if widgets.auto_raise_row.is_active() != self.config.auto_raise {
            widgets.auto_raise_row.set_active(self.config.auto_raise);
        }

        self.suppress_signals.set(false);
    }
}

#[relm4::component(pub)]
impl Component for WindowsView {
    type Init = ();
    type Input = WindowsMsg;
    type Output = String;
    type CommandOutput = ();

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Titlebar Actions",

                #[name = "double_click_row"]
                adw::ComboRow {
                    set_title: "Double-Click",
                    set_model: Some(&gtk4::StringList::new(
                        &TitlebarAction::ALL.iter().map(|a| a.label()).collect::<Vec<_>>()
                    )),
                    connect_selected_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetDoubleClick(row.selected()));
                        }
                    }
                },
                #[name = "middle_click_row"]
                adw::ComboRow {
                    set_title: "Middle-Click",
                    set_model: Some(&gtk4::StringList::new(
                        &TitlebarAction::ALL.iter().map(|a| a.label()).collect::<Vec<_>>()
                    )),
                    connect_selected_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetMiddleClick(row.selected()));
                        }
                    }
                },
                #[name = "secondary_click_row"]
                adw::ComboRow {
                    set_title: "Secondary-Click",
                    set_model: Some(&gtk4::StringList::new(
                        &TitlebarAction::ALL.iter().map(|a| a.label()).collect::<Vec<_>>()
                    )),
                    connect_selected_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetSecondaryClick(row.selected()));
                        }
                    }
                },
            },

            adw::PreferencesGroup {
                set_title: "Titlebar Buttons",

                #[name = "maximize_button_row"]
                adw::SwitchRow {
                    set_title: "Maximize",
                    set_active: model.config.show_maximize_button,
                    connect_active_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetMaximizeButton(row.is_active()));
                        }
                    }
                },
                #[name = "minimize_button_row"]
                adw::SwitchRow {
                    set_title: "Minimize",
                    set_active: model.config.show_minimize_button,
                    connect_active_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetMinimizeButton(row.is_active()));
                        }
                    }
                },
                adw::ActionRow {
                    set_title: "Placement",
                    add_suffix = &gtk4::Box {
                        add_css_class: "linked",
                        set_homogeneous: true,
                        set_valign: gtk4::Align::Center,

                        #[name = "placement_left_btn"]
                        gtk4::ToggleButton {
                            set_label: "Left",
                            set_active: model.config.button_placement == ButtonPlacement::Left,
                            connect_toggled[sender, suppress = model.suppress_signals.clone()] => move |btn| {
                                if !suppress.get() && btn.is_active() {
                                    sender.input(WindowsMsg::SetPlacement(ButtonPlacement::Left));
                                }
                            }
                        },
                        #[name = "placement_right_btn"]
                        gtk4::ToggleButton {
                            set_label: "Right",
                            set_active: model.config.button_placement == ButtonPlacement::Right,
                            connect_toggled[sender, suppress = model.suppress_signals.clone()] => move |btn| {
                                if !suppress.get() && btn.is_active() {
                                    sender.input(WindowsMsg::SetPlacement(ButtonPlacement::Right));
                                }
                            }
                        },
                    }
                },
            },

            adw::PreferencesGroup {
                set_title: "Click Actions",

                #[name = "attach_modal_row"]
                adw::SwitchRow {
                    set_title: "Attach Modal Dialogs",
                    set_subtitle: "When on, modal dialog windows are attached to their parent windows, and cannot be moved.",
                    set_active: model.config.attach_modal_dialogs,
                    connect_active_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetAttachModalDialogs(row.is_active()));
                        }
                    }
                },
                #[name = "center_new_row"]
                adw::SwitchRow {
                    set_title: "Center New Windows",
                    set_active: model.config.center_new_windows,
                    connect_active_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetCenterNewWindows(row.is_active()));
                        }
                    }
                },
                #[name = "action_key_row"]
                adw::ComboRow {
                    set_title: "Window Action Key",
                    set_model: Some(&gtk4::StringList::new(
                        &WindowActionKey::ALL.iter().map(|k| k.label()).collect::<Vec<_>>()
                    )),
                    connect_selected_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetActionKey(row.selected()));
                        }
                    }
                },
                #[name = "resize_right_row"]
                adw::SwitchRow {
                    set_title: "Resize with Secondary-Click",
                    set_active: model.config.resize_with_secondary_click,
                    connect_active_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetResizeWithSecondaryClick(row.is_active()));
                        }
                    }
                },
            },

            adw::PreferencesGroup {
                set_title: "Window Focus",

                #[name = "focus_mode_row"]
                adw::ComboRow {
                    set_title: "Focus Mode",
                    set_subtitle: model.config.focus_mode.subtitle(),
                    set_model: Some(&gtk4::StringList::new(
                        &FocusMode::ALL.iter().map(|m| m.label()).collect::<Vec<_>>()
                    )),
                    set_selected: focus_mode_index(model.config.focus_mode),
                    connect_selected_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetFocusMode(row.selected()));
                        }
                    }
                },
                #[name = "auto_raise_row"]
                adw::SwitchRow {
                    set_title: "Raise Windows When Focused",
                    set_sensitive: model.config.focus_mode != FocusMode::Click,
                    set_active: model.config.auto_raise,
                    connect_active_notify[sender, suppress = model.suppress_signals.clone()] => move |row| {
                        if !suppress.get() {
                            sender.input(WindowsMsg::SetAutoRaise(row.is_active()));
                        }
                    }
                },
            },

            adw::PreferencesGroup {
                gtk4::Button {
                    set_label: "Reset to Defaults",
                    add_css_class: "destructive-action",
                    add_css_class: "pill",
                    set_halign: gtk4::Align::End,
                    connect_clicked => WindowsMsg::Reset,
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = WindowsView {
            config: WindowsConfig::default(),
            double_click_options: TitlebarAction::ALL.to_vec(),
            middle_click_options: TitlebarAction::ALL.to_vec(),
            secondary_click_options: TitlebarAction::ALL.to_vec(),
            action_key_options: WindowActionKey::ALL.to_vec(),
            suppress_signals: Rc::new(Cell::new(true)),
        };
        if let Err(e) = model.load_current() {
            let _ = sender.output(format!("Failed to load window settings: {e}"));
        }
        let widgets = view_output!();
        widgets
            .placement_right_btn
            .set_group(Some(&widgets.placement_left_btn));
        model.sync_widgets(&widgets);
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
            WindowsMsg::SetDoubleClick(idx) => {
                let prev = self.config.clone();
                let action = self
                    .double_click_options
                    .get(idx as usize)
                    .cloned()
                    .unwrap_or(TitlebarAction::ToggleMaximize);
                self.config.double_click_action = action.clone();
                let res =
                    LinomeService::system().and_then(|s| s.set_window_double_click_action(action));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetMiddleClick(idx) => {
                let prev = self.config.clone();
                let action = self
                    .middle_click_options
                    .get(idx as usize)
                    .cloned()
                    .unwrap_or(TitlebarAction::ToggleMaximize);
                self.config.middle_click_action = action.clone();
                let res =
                    LinomeService::system().and_then(|s| s.set_window_middle_click_action(action));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetSecondaryClick(idx) => {
                let prev = self.config.clone();
                let action = self
                    .secondary_click_options
                    .get(idx as usize)
                    .cloned()
                    .unwrap_or(TitlebarAction::ToggleMaximize);
                self.config.secondary_click_action = action.clone();
                let res = LinomeService::system()
                    .and_then(|s| s.set_window_secondary_click_action(action));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetMaximizeButton(v) => {
                let prev = self.config.clone();
                self.config.show_maximize_button = v;
                let res = LinomeService::system()
                    .and_then(|s| s.update_window_button_layout(None, Some(v), None));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetMinimizeButton(v) => {
                let prev = self.config.clone();
                self.config.show_minimize_button = v;
                let res = LinomeService::system()
                    .and_then(|s| s.update_window_button_layout(Some(v), None, None));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetPlacement(placement) => {
                let prev = self.config.clone();
                self.config.button_placement = placement;
                let res = LinomeService::system()
                    .and_then(|s| s.update_window_button_layout(None, None, Some(placement)));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetAttachModalDialogs(v) => {
                let prev = self.config.clone();
                self.config.attach_modal_dialogs = v;
                let res =
                    LinomeService::system().and_then(|s| s.set_window_attach_modal_dialogs(v));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetCenterNewWindows(v) => {
                let prev = self.config.clone();
                self.config.center_new_windows = v;
                let res = LinomeService::system().and_then(|s| s.set_window_center_new_windows(v));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetActionKey(idx) => {
                let prev = self.config.clone();
                let key = self
                    .action_key_options
                    .get(idx as usize)
                    .cloned()
                    .unwrap_or(WindowActionKey::Super);
                self.config.action_key = key.clone();
                let res = LinomeService::system().and_then(|s| s.set_window_action_key(key));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetResizeWithSecondaryClick(v) => {
                let prev = self.config.clone();
                self.config.resize_with_secondary_click = v;
                let res = LinomeService::system()
                    .and_then(|s| s.set_window_resize_with_secondary_click(v));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetFocusMode(idx) => {
                let prev = self.config.clone();
                let mode = focus_mode_from_index(idx);
                self.config.focus_mode = mode;
                widgets
                    .focus_mode_row
                    .set_subtitle(self.config.focus_mode.subtitle());
                widgets
                    .auto_raise_row
                    .set_sensitive(self.config.focus_mode != FocusMode::Click);
                let res = LinomeService::system().and_then(|s| s.set_window_focus_mode(mode));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::SetAutoRaise(v) => {
                let prev = self.config.clone();
                self.config.auto_raise = v;
                let res = LinomeService::system().and_then(|s| s.set_window_auto_raise(v));
                self.apply_result(res, prev, widgets, &sender);
            }
            WindowsMsg::Reload => {
                if let Err(e) = self.load_current() {
                    let _ = sender.output(format!("Failed to load window settings: {e}"));
                }
                self.sync_widgets(widgets);
            }
            WindowsMsg::Reset => match LinomeService::system().and_then(|s| s.reset_windows()) {
                Ok(()) => {
                    let toast = match self.load_current() {
                        Ok(()) => "Window settings reset to defaults".to_string(),
                        Err(e) => {
                            format!("Window settings reset to defaults, but failed to reload: {e}")
                        }
                    };
                    self.sync_widgets(widgets);
                    let _ = sender.output(toast);
                }
                Err(e) => {
                    let _ = sender.output(format!("Failed to reset window settings: {e}"));
                }
            },
        }
        self.update_view(widgets, sender);
    }
}
