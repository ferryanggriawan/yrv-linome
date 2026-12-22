use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::{CustomStartupRequest, DesktopAppInfo, LinomeService, StartupApp};
use relm4::prelude::*;

pub(super) fn app_subtitle(comment: Option<&str>, exec: &str) -> String {
    match comment {
        Some(c) if !c.trim().is_empty() => c.trim().to_string(),
        _ => exec.trim().to_string(),
    }
}

pub(super) fn app_icon_name(icon: Option<&str>) -> String {
    match icon {
        Some(name) if !name.trim().is_empty() => name.trim().to_string(),
        _ => "application-x-executable-symbolic".to_string(),
    }
}

fn matches_app_query(app: &DesktopAppInfo, query: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        true
    } else {
        app.name.to_ascii_lowercase().contains(&q)
            || app.id.to_ascii_lowercase().contains(&q)
            || app
                .comment
                .as_deref()
                .is_some_and(|c| c.to_ascii_lowercase().contains(&q))
    }
}

#[cfg(test)]
pub(super) fn filter_available_apps<'a>(
    apps: &'a [DesktopAppInfo],
    existing_ids: &HashSet<String>,
    query: &str,
) -> Vec<&'a DesktopAppInfo> {
    apps.iter()
        .filter(|app| !existing_ids.contains(&app.id))
        .filter(|app| matches_app_query(app, query))
        .collect()
}

fn make_app_icon(icon: Option<&str>) -> gtk4::Image {
    let icon_value = app_icon_name(icon);
    let img = if icon_value.starts_with('/') && std::path::Path::new(&icon_value).is_file() {
        gtk4::Image::from_file(&icon_value)
    } else {
        gtk4::Image::from_icon_name(&icon_value)
    };
    img.set_pixel_size(32);
    img
}

fn attach_escape_close(window: &adw::Window) {
    let key_controller = gtk4::EventControllerKey::new();
    let window_weak = window.downgrade();
    key_controller.connect_key_pressed(move |_, key, _, _| {
        if key == gtk4::gdk::Key::Escape {
            if let Some(win) = window_weak.upgrade() {
                win.close();
            }
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    window.add_controller(key_controller);
}

#[derive(Debug)]
pub enum StartupMsg {
    OpenAppChooser,
    OpenCustomDialog,
    AddApp(String),
    CustomAdded(StartupApp),
    ToggleEnabled {
        id: String,
        enabled: bool,
    },
    Remove(String),
    Reload,
}

#[derive(Debug)]
pub enum StartupCmdOutput {
    AvailableApps(Result<Vec<DesktopAppInfo>, String>),
}

pub struct StartupView {
    pub(super) apps: Vec<StartupApp>,
    loading_chooser: bool,
}

impl StartupView {
    fn load_apps(&mut self) -> Result<(), String> {
        let service = LinomeService::system().map_err(|e| e.to_string())?;
        self.apps = service.list_startup_apps().map_err(|e| e.to_string())?;
        Ok(())
    }

    fn rebuild_list(&self, widgets: &StartupViewWidgets, sender: &ComponentSender<Self>) {
        while let Some(child) = widgets.apps_list.first_child() {
            widgets.apps_list.remove(&child);
        }

        if self.apps.is_empty() {
            widgets.content_stack.set_visible_child_name("empty");
            return;
        }

        widgets.content_stack.set_visible_child_name("list");
        for app in &self.apps {
            let escaped_title = gtk4::glib::markup_escape_text(&app.name);
            let escaped_sub =
                gtk4::glib::markup_escape_text(&app_subtitle(app.comment.as_deref(), &app.exec));

            let row = adw::ActionRow::builder()
                .title(escaped_title.as_str())
                .subtitle(escaped_sub.as_str())
                .build();
            row.add_prefix(&make_app_icon(app.icon.as_deref()));

            let toggle = gtk4::Switch::builder()
                .active(app.enabled)
                .valign(gtk4::Align::Center)
                .tooltip_text(if app.enabled {
                    "Disable at login"
                } else {
                    "Enable at login"
                })
                .build();
            let toggle_id = app.id.clone();
            let toggle_sender = sender.clone();
            toggle.connect_active_notify(move |sw| {
                let active = sw.is_active();
                sw.set_tooltip_text(Some(if active {
                    "Disable at login"
                } else {
                    "Enable at login"
                }));
                toggle_sender.input(StartupMsg::ToggleEnabled {
                    id: toggle_id.clone(),
                    enabled: active,
                });
            });

            let remove_btn = gtk4::Button::builder()
                .icon_name("user-trash-symbolic")
                .valign(gtk4::Align::Center)
                .tooltip_text("Remove")
                .build();
            remove_btn.add_css_class("flat");
            let remove_id = app.id.clone();
            let remove_sender = sender.clone();
            remove_btn.connect_clicked(move |_| {
                remove_sender.input(StartupMsg::Remove(remove_id.clone()));
            });

            row.add_suffix(&toggle);
            row.add_suffix(&remove_btn);
            widgets.apps_list.append(&row);
        }
    }

    fn show_app_chooser(
        &self,
        root: &adw::PreferencesPage,
        sender: &ComponentSender<Self>,
        available: Vec<DesktopAppInfo>,
    ) {
        let existing_ids: HashSet<String> = self.apps.iter().map(|a| a.id.clone()).collect();

        let dialog = adw::Window::builder()
            .title("Select Application")
            .modal(true)
            .default_width(440)
            .default_height(500)
            .build();
        attach_escape_close(&dialog);
        if let Some(parent) = root.root().and_then(|r| r.downcast::<gtk4::Window>().ok()) {
            dialog.set_transient_for(Some(&parent));
        }

        let header = adw::HeaderBar::new();
        header.set_show_start_title_buttons(false);
        header.set_show_end_title_buttons(false);

        let cancel_btn = gtk4::Button::with_label("Cancel");
        let add_btn = gtk4::Button::with_label("Add");
        add_btn.add_css_class("suggested-action");
        add_btn.set_sensitive(false);
        header.pack_start(&cancel_btn);
        header.pack_end(&add_btn);

        let search_entry = gtk4::SearchEntry::builder()
            .placeholder_text("Search applications...")
            .margin_start(12)
            .margin_end(12)
            .margin_top(8)
            .margin_bottom(8)
            .build();

        let list_box = gtk4::ListBox::builder()
            .selection_mode(gtk4::SelectionMode::Single)
            .activate_on_single_click(false)
            .build();
        list_box.add_css_class("boxed-list");
        let placeholder = gtk4::Label::builder()
            .label("No matching applications available.")
            .margin_top(24)
            .margin_bottom(24)
            .margin_start(12)
            .margin_end(12)
            .build();
        placeholder.add_css_class("dim-label");
        list_box.set_placeholder(Some(&placeholder));

        let scrolled = gtk4::ScrolledWindow::builder()
            .vexpand(true)
            .margin_start(12)
            .margin_end(12)
            .margin_bottom(12)
            .child(&list_box)
            .build();

        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        content.append(&search_entry);
        content.append(&scrolled);

        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.add_top_bar(&header);
        toolbar_view.set_content(Some(&content));
        dialog.set_content(Some(&toolbar_view));

        let selected_id: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let displayed_apps: Rc<Vec<DesktopAppInfo>> = Rc::new(
            available
                .into_iter()
                .filter(|app| !existing_ids.contains(&app.id))
                .collect(),
        );
        let query_state: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));

        for app in displayed_apps.iter() {
            let escaped_title = gtk4::glib::markup_escape_text(&app.name);
            let escaped_sub =
                gtk4::glib::markup_escape_text(&app_subtitle(app.comment.as_deref(), &app.id));
            let row = adw::ActionRow::builder()
                .title(escaped_title.as_str())
                .subtitle(escaped_sub.as_str())
                .activatable(true)
                .build();
            row.add_prefix(&make_app_icon(app.icon.as_deref()));
            list_box.append(&row);
        }

        {
            let displayed_apps = displayed_apps.clone();
            let query_state = query_state.clone();
            list_box.set_filter_func(move |row| {
                let Some(app) = displayed_apps.get(row.index() as usize) else {
                    return false;
                };
                matches_app_query(app, &query_state.borrow())
            });
        }

        {
            let list_box_weak = list_box.downgrade();
            let displayed_apps = displayed_apps.clone();
            let query_state = query_state.clone();
            search_entry.connect_search_changed(move |entry| {
                let Some(list_box) = list_box_weak.upgrade() else {
                    return;
                };
                let query = entry.text().to_string();
                *query_state.borrow_mut() = query.clone();
                list_box.invalidate_filter();
                if let Some(row) = list_box.selected_row() {
                    let still_visible = displayed_apps
                        .get(row.index() as usize)
                        .is_some_and(|app| matches_app_query(app, &query));
                    if !still_visible {
                        list_box.unselect_all();
                    }
                }
            });
        }

        {
            let displayed_apps = displayed_apps.clone();
            let selected_id = selected_id.clone();
            let add_btn_weak = add_btn.downgrade();
            list_box.connect_row_selected(move |_, row| {
                let Some(add_btn) = add_btn_weak.upgrade() else {
                    return;
                };
                if let Some(row) = row {
                    let id = displayed_apps.get(row.index() as usize).map(|a| a.id.clone());
                    add_btn.set_sensitive(id.is_some());
                    *selected_id.borrow_mut() = id;
                } else {
                    add_btn.set_sensitive(false);
                    *selected_id.borrow_mut() = None;
                }
            });
        }

        {
            let dialog_weak = dialog.downgrade();
            let sender = sender.clone();
            list_box.connect_row_activated(move |_, row| {
                if let Some(id) = displayed_apps.get(row.index() as usize).map(|a| a.id.clone()) {
                    sender.input(StartupMsg::AddApp(id));
                    if let Some(dialog) = dialog_weak.upgrade() {
                        dialog.close();
                    }
                }
            });
        }

        {
            let dialog_weak = dialog.downgrade();
            cancel_btn.connect_clicked(move |_| {
                if let Some(dialog) = dialog_weak.upgrade() {
                    dialog.close();
                }
            });
        }

        {
            let dialog_weak = dialog.downgrade();
            let sender = sender.clone();
            add_btn.connect_clicked(move |_| {
                if let Some(id) = selected_id.borrow().clone() {
                    sender.input(StartupMsg::AddApp(id));
                    if let Some(dialog) = dialog_weak.upgrade() {
                        dialog.close();
                    }
                }
            });
        }

        dialog.present();
    }

    fn show_custom_dialog(&self, root: &adw::PreferencesPage, sender: &ComponentSender<Self>) {
        let dialog = adw::Window::builder()
            .title("Add Custom Command")
            .modal(true)
            .default_width(420)
            .default_height(280)
            .build();
        attach_escape_close(&dialog);
        if let Some(parent) = root.root().and_then(|r| r.downcast::<gtk4::Window>().ok()) {
            dialog.set_transient_for(Some(&parent));
        }

        let header = adw::HeaderBar::new();
        header.set_show_start_title_buttons(false);
        header.set_show_end_title_buttons(false);

        let cancel_btn = gtk4::Button::with_label("Cancel");
        let add_btn = gtk4::Button::with_label("Add");
        add_btn.add_css_class("suggested-action");
        add_btn.set_sensitive(false);
        header.pack_start(&cancel_btn);
        header.pack_end(&add_btn);

        let name_row = adw::EntryRow::builder().title("Name").build();
        let exec_row = adw::EntryRow::builder().title("Command").build();
        let comment_row = adw::EntryRow::builder().title("Comment (optional)").build();

        let group = adw::PreferencesGroup::builder()
            .margin_start(16)
            .margin_end(16)
            .margin_top(16)
            .margin_bottom(12)
            .build();
        group.add(&name_row);
        group.add(&exec_row);
        group.add(&comment_row);

        let error_label = gtk4::Label::builder()
            .visible(false)
            .wrap(true)
            .xalign(0.0)
            .margin_start(16)
            .margin_end(16)
            .margin_bottom(12)
            .build();
        error_label.add_css_class("error");

        let content_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        content_box.append(&group);
        content_box.append(&error_label);

        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.add_top_bar(&header);
        toolbar_view.set_content(Some(&content_box));
        dialog.set_content(Some(&toolbar_view));

        let sync_sensitive = {
            let name_row_weak = name_row.downgrade();
            let exec_row_weak = exec_row.downgrade();
            let add_btn_weak = add_btn.downgrade();
            let error_label_weak = error_label.downgrade();
            move || {
                let (Some(name_row), Some(exec_row), Some(add_btn), Some(error_label)) = (
                    name_row_weak.upgrade(),
                    exec_row_weak.upgrade(),
                    add_btn_weak.upgrade(),
                    error_label_weak.upgrade(),
                ) else {
                    return;
                };
                error_label.set_visible(false);
                let valid =
                    !name_row.text().trim().is_empty() && !exec_row.text().trim().is_empty();
                add_btn.set_sensitive(valid);
            }
        };

        {
            let sync = sync_sensitive.clone();
            name_row.connect_changed(move |_| sync());
        }
        {
            let sync = sync_sensitive;
            exec_row.connect_changed(move |_| sync());
        }
        {
            let error_label_weak = error_label.downgrade();
            comment_row.connect_changed(move |_| {
                if let Some(error_label) = error_label_weak.upgrade() {
                    error_label.set_visible(false);
                }
            });
        }

        {
            let dialog_weak = dialog.downgrade();
            cancel_btn.connect_clicked(move |_| {
                if let Some(dialog) = dialog_weak.upgrade() {
                    dialog.close();
                }
            });
        }

        let submit: Rc<dyn Fn()> = {
            let dialog_weak = dialog.downgrade();
            let sender = sender.clone();
            let error_label_weak = error_label.downgrade();
            let name_row_weak = name_row.downgrade();
            let exec_row_weak = exec_row.downgrade();
            let comment_row_weak = comment_row.downgrade();
            Rc::new(move || {
                let (
                    Some(dialog),
                    Some(error_label),
                    Some(name_row),
                    Some(exec_row),
                    Some(comment_row),
                ) = (
                    dialog_weak.upgrade(),
                    error_label_weak.upgrade(),
                    name_row_weak.upgrade(),
                    exec_row_weak.upgrade(),
                    comment_row_weak.upgrade(),
                )
                else {
                    return;
                };
                let name = name_row.text().trim().to_string();
                let exec = exec_row.text().trim().to_string();
                let raw_comment = comment_row.text().trim().to_string();
                let comment = if raw_comment.is_empty() {
                    None
                } else {
                    Some(raw_comment)
                };
                if !name.is_empty() && !exec.is_empty() {
                    let req = CustomStartupRequest {
                        name,
                        exec,
                        comment,
                    };
                    match LinomeService::system().and_then(|s| s.add_custom_startup_app(&req)) {
                        Ok(app) => {
                            sender.input(StartupMsg::CustomAdded(app));
                            dialog.close();
                        }
                        Err(e) => {
                            error_label.set_label(&format!("Failed to add custom command: {e}"));
                            error_label.set_visible(true);
                        }
                    }
                }
            })
        };

        {
            let submit = submit.clone();
            add_btn.connect_clicked(move |_| submit());
        }
        {
            let submit = submit.clone();
            name_row.connect_entry_activated(move |_| submit());
        }
        {
            let submit = submit.clone();
            exec_row.connect_entry_activated(move |_| submit());
        }
        {
            let submit = submit;
            comment_row.connect_entry_activated(move |_| submit());
        }

        dialog.present();
    }
}

#[relm4::component(pub)]
impl Component for StartupView {
    type Init = ();
    type Input = StartupMsg;
    type Output = String;
    type CommandOutput = StartupCmdOutput;

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Startup Applications",
                set_description: Some("Startup applications are automatically started when you log in."),
                #[wrap(Some)]
                set_header_suffix = &gtk4::Box {
                    set_spacing: 6,
                    set_valign: gtk4::Align::Center,

                    gtk4::Button {
                        add_css_class: "suggested-action",
                        #[wrap(Some)]
                        set_child = &adw::ButtonContent {
                            set_icon_name: "list-add-symbolic",
                            set_label: "Add App",
                        },
                        connect_clicked => StartupMsg::OpenAppChooser,
                    },
                    gtk4::Button {
                        set_label: "Custom Command",
                        connect_clicked => StartupMsg::OpenCustomDialog,
                    },
                },

                #[name = "content_stack"]
                gtk4::Stack {
                    set_transition_type: gtk4::StackTransitionType::Crossfade,

                    add_named[Some("empty")] = &adw::StatusPage {
                        set_icon_name: Some("system-run-symbolic"),
                        set_title: "No Startup Applications",
                        set_description: Some("Add an application or custom command to start automatically on login."),
                    },

                    #[name = "apps_list"]
                    add_named[Some("list")] = &gtk4::ListBox {
                        add_css_class: "boxed-list",
                        set_selection_mode: gtk4::SelectionMode::None,
                    },
                },
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = StartupView {
            apps: Vec::new(),
            loading_chooser: false,
        };
        if let Err(e) = model.load_apps() {
            let _ = sender.output(format!("Failed to load startup applications: {e}"));
        }
        let widgets = view_output!();
        model.rebuild_list(&widgets, &sender);
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match msg {
            StartupMsg::OpenAppChooser => {
                if self.loading_chooser {
                    return;
                }
                self.loading_chooser = true;
                sender.spawn_oneshot_command(|| {
                    let result = LinomeService::system()
                        .map(|s| s.discover_installed_apps())
                        .map_err(|e| e.to_string());
                    StartupCmdOutput::AvailableApps(result)
                });
            }
            StartupMsg::OpenCustomDialog => {
                self.show_custom_dialog(root, &sender);
            }
            StartupMsg::AddApp(id) => {
                match LinomeService::system().and_then(|s| s.add_startup_app(&id)) {
                    Ok(app) => {
                        let toast = match self.load_apps() {
                            Ok(()) => format!("Added {} to startup", app.name),
                            Err(e) => {
                                format!("Added {} to startup, but failed to reload list: {e}", app.name)
                            }
                        };
                        self.rebuild_list(widgets, &sender);
                        let _ = sender.output(toast);
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to add startup app: {e}"));
                    }
                }
            }
            StartupMsg::CustomAdded(app) => {
                let toast = match self.load_apps() {
                    Ok(()) => format!("Added {} to startup", app.name),
                    Err(e) => {
                        format!(
                            "Added {} to startup, but failed to reload list: {e}",
                            app.name
                        )
                    }
                };
                self.rebuild_list(widgets, &sender);
                let _ = sender.output(toast);
            }
            StartupMsg::ToggleEnabled { id, enabled } => {
                match LinomeService::system().and_then(|s| s.set_startup_app_enabled(&id, enabled))
                {
                    Ok(app) => {
                        if let Some(entry) = self.apps.iter_mut().find(|a| a.id == app.id) {
                            entry.enabled = app.enabled;
                        }
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to update startup app: {e}"));
                        if let Err(load_err) = self.load_apps() {
                            let _ = sender.output(format!(
                                "Failed to reload startup applications: {load_err}"
                            ));
                        }
                        self.rebuild_list(widgets, &sender);
                    }
                }
            }
            StartupMsg::Remove(id) => {
                match LinomeService::system().and_then(|s| s.remove_startup_app(&id)) {
                    Ok(_) => {
                        let toast = match self.load_apps() {
                            Ok(()) => "Startup application removed".to_string(),
                            Err(e) => {
                                format!("Startup application removed, but failed to reload list: {e}")
                            }
                        };
                        self.rebuild_list(widgets, &sender);
                        let _ = sender.output(toast);
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to remove startup app: {e}"));
                    }
                }
            }
            StartupMsg::Reload => {
                if let Err(e) = self.load_apps() {
                    let _ = sender.output(format!("Failed to load startup applications: {e}"));
                }
                self.rebuild_list(widgets, &sender);
            }
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            StartupCmdOutput::AvailableApps(result) => {
                self.loading_chooser = false;
                match result {
                    Ok(available) => self.show_app_chooser(root, &sender, available),
                    Err(e) => {
                        let _ = sender.output(format!("Failed to list installed applications: {e}"));
                    }
                }
            }
        }
        self.update_view(widgets, sender);
    }
}
