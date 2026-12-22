use std::cell::Cell;
use std::rc::Rc;
use std::sync::Once;

use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::{infer_theme_style, AccentColor, AppearanceConfig, ColorScheme, LinomeService};
use relm4::prelude::*;

static ACCENT_CSS_INIT: Once = Once::new();

fn ensure_accent_css() {
    ACCENT_CSS_INIT.call_once(|| {
        let mut css = String::from(
            r#"
button.accent-swatch {
    min-width: 26px;
    min-height: 26px;
    padding: 0;
    border-radius: 9999px;
    border: 2px solid transparent;
    background-image: none;
    box-shadow: inset 0 0 0 1px alpha(black, 0.18);
    color: white;
    outline: 2px solid transparent;
    outline-offset: 2px;
    transition: transform 120ms ease-out, box-shadow 120ms ease-out, outline-color 120ms ease-out;
}
button.accent-swatch image {
    transition: opacity 120ms ease-out;
}
button.accent-swatch:hover {
    transform: scale(1.14);
    box-shadow: inset 0 0 0 1px alpha(black, 0.25), 0 2px 6px alpha(black, 0.22);
}
button.accent-swatch:active {
    transform: scale(0.96);
}
button.accent-swatch:focus-visible {
    outline: 2px solid @accent_color;
    outline-offset: 3px;
}
"#,
        );
        for color in AccentColor::ALL {
            let name = color.as_str();
            let hex = color.hex();
            css.push_str(&format!(
                "button.accent-swatch.accent-{name} {{ background-color: {hex}; }}\n\
                 button.accent-swatch.accent-{name}.selected {{ outline-color: {hex}; }}\n"
            ));
        }
        relm4::set_global_css(&css);
    });
}

pub(super) fn build_theme_options(discovered: &[String], current: &str) -> (Vec<String>, u32) {
    if let Some(pos) = discovered.iter().position(|t| t == current) {
        return (discovered.to_vec(), pos as u32);
    }
    if !current.is_empty() {
        let mut options = Vec::with_capacity(discovered.len() + 1);
        options.push(current.to_string());
        options.extend(discovered.iter().cloned());
        return (options, 0);
    }
    (discovered.to_vec(), gtk4::INVALID_LIST_POSITION)
}

fn sync_combo_row(row: &adw::ComboRow, options: &[String], selected: u32) {
    let refs: Vec<&str> = options.iter().map(String::as_str).collect();
    row.set_model(Some(&gtk4::StringList::new(&refs)));
    row.set_selected(selected);
}

fn selected_combo_string(row: &adw::ComboRow) -> Option<String> {
    row.selected_item()
        .and_then(|obj| obj.downcast::<gtk4::StringObject>().ok())
        .map(|s| s.string().to_string())
}

fn apply_live_icon_theme(theme: &str) {
    if !theme.is_empty() {
        if let Some(settings) = gtk4::Settings::default() {
            settings.set_gtk_icon_theme_name(Some(theme));
        }
    }
}

fn apply_live_cursor_theme(theme: &str) {
    if !theme.is_empty() {
        if let Some(settings) = gtk4::Settings::default() {
            settings.set_gtk_cursor_theme_name(Some(theme));
        }
    }
}

#[derive(Debug)]
pub enum AppearanceMsg {
    SetSchemeIndex(u32),
    SelectAccent(AccentColor),
    SelectGtkTheme(String),
    SelectIconTheme(String),
    SelectCursorTheme(String),
    RescanThemes,
    Apply,
    Reload,
}

pub struct AppearanceView {
    scheme_index: u32,
    accent_color: AccentColor,
    accent_swatches: Vec<(AccentColor, gtk4::Button, gtk4::Image)>,
    gtk_theme: String,
    icon_theme: String,
    cursor_theme: String,
    available_gtk_themes: Vec<String>,
    available_icon_themes: Vec<String>,
    available_cursor_themes: Vec<String>,
    gtk_theme_options: Vec<String>,
    icon_theme_options: Vec<String>,
    cursor_theme_options: Vec<String>,
    suppress_theme_signals: Rc<Cell<bool>>,
}

impl AppearanceView {
    fn sync_accent_swatches(&self) {
        for (color, button, check) in &self.accent_swatches {
            if *color == self.accent_color {
                button.add_css_class("selected");
                check.set_opacity(1.0);
            } else {
                button.remove_css_class("selected");
                check.set_opacity(0.0);
            }
        }
    }

    fn sync_theme_rows(&mut self, widgets: &AppearanceViewWidgets) {
        self.suppress_theme_signals.set(true);
        let (gtk_options, gtk_idx) =
            build_theme_options(&self.available_gtk_themes, &self.gtk_theme);
        self.gtk_theme_options = gtk_options;
        sync_combo_row(&widgets.gtk_theme_row, &self.gtk_theme_options, gtk_idx);

        let (icon_options, icon_idx) =
            build_theme_options(&self.available_icon_themes, &self.icon_theme);
        self.icon_theme_options = icon_options;
        sync_combo_row(&widgets.icon_theme_row, &self.icon_theme_options, icon_idx);

        let (cursor_options, cursor_idx) =
            build_theme_options(&self.available_cursor_themes, &self.cursor_theme);
        self.cursor_theme_options = cursor_options;
        sync_combo_row(
            &widgets.cursor_theme_row,
            &self.cursor_theme_options,
            cursor_idx,
        );
        self.suppress_theme_signals.set(false);
    }

    fn load_current(&mut self) {
        if let Ok(service) = LinomeService::system() {
            self.available_gtk_themes = service.list_gtk_themes();
            self.available_icon_themes = service.list_icon_themes();
            self.available_cursor_themes = service.list_cursor_themes();
            if let Ok(cfg) = service.get_appearance() {
                self.scheme_index = ColorScheme::ALL
                    .iter()
                    .position(|s| *s == cfg.color_scheme)
                    .unwrap_or(0) as u32;
                self.accent_color = cfg.accent_color;
                self.gtk_theme = cfg.gtk_theme;
                self.icon_theme = cfg.icon_theme;
                self.cursor_theme = cfg.cursor_theme;
            }
        }
    }
}

#[relm4::component(pub)]
impl Component for AppearanceView {
    type Init = ();
    type Input = AppearanceMsg;
    type Output = String;
    type CommandOutput = ();

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Discovered Counts",
                adw::ActionRow {
                    set_title: "Installed GTK / Icon / Cursor themes",
                    #[watch]
                    set_subtitle: &format!(
                        "{} GTK themes, {} icon themes, {} cursor themes",
                        model.available_gtk_themes.len(),
                        model.available_icon_themes.len(),
                        model.available_cursor_themes.len()
                    ),
                    add_suffix = &gtk4::Button {
                        set_icon_name: "view-refresh-symbolic",
                        add_css_class: "flat",
                        set_valign: gtk4::Align::Center,
                        set_tooltip_text: Some("Rescan installed themes"),
                        connect_clicked => AppearanceMsg::RescanThemes,
                    },
                }
            },
            adw::PreferencesGroup {
                set_title: "Style & Themes",
                set_description: Some("Configure color scheme, accent color, and installed GTK, icon, and cursor themes."),

                #[name = "scheme_row"]
                adw::ComboRow {
                    set_title: "Color scheme",
                    set_model: Some(&gtk4::StringList::new(&["default", "prefer-dark", "prefer-light"])),
                    set_selected: model.scheme_index,
                    connect_selected_notify[sender] => move |row| {
                        sender.input(AppearanceMsg::SetSchemeIndex(row.selected()));
                    }
                },
                #[name = "accent_row"]
                adw::ActionRow {
                    set_title: "Accent color",
                    #[watch]
                    set_subtitle: model.accent_color.label(),
                    #[name = "accent_box"]
                    add_suffix = &gtk4::Box {
                        set_orientation: gtk4::Orientation::Horizontal,
                        set_spacing: 6,
                        set_valign: gtk4::Align::Center,
                    }
                },
                #[name = "gtk_theme_row"]
                adw::ComboRow {
                    set_title: "GTK theme",
                    set_enable_search: true,
                    set_expression: Some(gtk4::PropertyExpression::new(
                        gtk4::StringObject::static_type(),
                        gtk4::Expression::NONE,
                        "string",
                    )),
                },
                #[name = "icon_theme_row"]
                adw::ComboRow {
                    set_title: "Icon theme",
                    set_enable_search: true,
                    set_expression: Some(gtk4::PropertyExpression::new(
                        gtk4::StringObject::static_type(),
                        gtk4::Expression::NONE,
                        "string",
                    )),
                },
                #[name = "cursor_theme_row"]
                adw::ComboRow {
                    set_title: "Cursor theme",
                    set_enable_search: true,
                    set_expression: Some(gtk4::PropertyExpression::new(
                        gtk4::StringObject::static_type(),
                        gtk4::Expression::NONE,
                        "string",
                    )),
                },
            },
            adw::PreferencesGroup {
                gtk4::Button {
                    set_label: "Apply Appearance",
                    add_css_class: "suggested-action",
                    add_css_class: "pill",
                    set_halign: gtk4::Align::End,
                    connect_clicked => AppearanceMsg::Apply,
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        ensure_accent_css();
        let mut model = AppearanceView {
            scheme_index: 0,
            accent_color: AccentColor::Blue,
            accent_swatches: Vec::new(),
            gtk_theme: String::new(),
            icon_theme: String::new(),
            cursor_theme: String::new(),
            available_gtk_themes: Vec::new(),
            available_icon_themes: Vec::new(),
            available_cursor_themes: Vec::new(),
            gtk_theme_options: Vec::new(),
            icon_theme_options: Vec::new(),
            cursor_theme_options: Vec::new(),
            suppress_theme_signals: Rc::new(Cell::new(false)),
        };
        model.load_current();
        let widgets = view_output!();
        model.sync_theme_rows(&widgets);

        {
            let suppress = model.suppress_theme_signals.clone();
            let s = sender.clone();
            widgets.gtk_theme_row.connect_selected_notify(move |row| {
                if !suppress.get() {
                    if let Some(theme) = selected_combo_string(row) {
                        s.input(AppearanceMsg::SelectGtkTheme(theme));
                    }
                }
            });
        }
        {
            let suppress = model.suppress_theme_signals.clone();
            let s = sender.clone();
            widgets.icon_theme_row.connect_selected_notify(move |row| {
                if !suppress.get() {
                    if let Some(theme) = selected_combo_string(row) {
                        s.input(AppearanceMsg::SelectIconTheme(theme));
                    }
                }
            });
        }
        {
            let suppress = model.suppress_theme_signals.clone();
            let s = sender.clone();
            widgets.cursor_theme_row.connect_selected_notify(move |row| {
                if !suppress.get() {
                    if let Some(theme) = selected_combo_string(row) {
                        s.input(AppearanceMsg::SelectCursorTheme(theme));
                    }
                }
            });
        }
        for color in AccentColor::ALL {
            let button = gtk4::Button::new();
            button.set_valign(gtk4::Align::Center);
            button.set_halign(gtk4::Align::Center);
            button.set_tooltip_text(Some(color.label()));
            button.set_cursor_from_name(Some("pointer"));
            button.add_css_class("accent-swatch");
            button.add_css_class(&format!("accent-{}", color.as_str()));

            let check = gtk4::Image::from_icon_name("object-select-symbolic");
            check.set_pixel_size(14);
            button.set_child(Some(&check));

            let selected_color = *color;
            let btn_sender = sender.clone();
            button.connect_clicked(move |_| {
                btn_sender.input(AppearanceMsg::SelectAccent(selected_color));
            });

            widgets.accent_box.append(&button);
            model.accent_swatches.push((*color, button, check));
        }
        model.sync_accent_swatches();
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
            AppearanceMsg::SetSchemeIndex(i) => self.scheme_index = i,
            AppearanceMsg::SelectAccent(color) => {
                if self.accent_color != color {
                    let previous = self.accent_color;
                    self.accent_color = color;
                    self.sync_accent_swatches();
                    if let Err(e) =
                        LinomeService::system().and_then(|s| s.set_accent_color(color))
                    {
                        self.accent_color = previous;
                        self.sync_accent_swatches();
                        let _ = sender.output(format!("Failed to update accent color: {e}"));
                    }
                }
            }
            AppearanceMsg::SelectGtkTheme(selected) => {
                if self.gtk_theme != selected {
                    let previous_theme = std::mem::replace(&mut self.gtk_theme, selected.clone());
                    let previous_scheme_index = self.scheme_index;
                    let previous_accent = self.accent_color;
                    let (inferred_scheme, inferred_accent) = infer_theme_style(&selected);

                    let result = LinomeService::system().and_then(|service| {
                        service.set_gtk_theme(&selected)?;
                        if let Some(scheme) = inferred_scheme {
                            service.set_color_scheme(scheme)?;
                        }
                        if let Some(accent) = inferred_accent {
                            service.set_accent_color(accent)?;
                        }
                        Ok(())
                    });

                    match result {
                        Ok(()) => {
                            if let Some(scheme) = inferred_scheme {
                                self.scheme_index = ColorScheme::ALL
                                    .iter()
                                    .position(|s| *s == scheme)
                                    .unwrap_or(0)
                                    as u32;
                                if widgets.scheme_row.selected() != self.scheme_index {
                                    widgets.scheme_row.set_selected(self.scheme_index);
                                }
                            }
                            if let Some(accent) = inferred_accent {
                                self.accent_color = accent;
                                self.sync_accent_swatches();
                            }
                        }
                        Err(e) => {
                            self.gtk_theme = previous_theme;
                            self.scheme_index = previous_scheme_index;
                            self.accent_color = previous_accent;
                            self.sync_theme_rows(widgets);
                            self.sync_accent_swatches();
                            if widgets.scheme_row.selected() != self.scheme_index {
                                widgets.scheme_row.set_selected(self.scheme_index);
                            }
                            let _ = sender.output(format!("Failed to update GTK theme: {e}"));
                        }
                    }
                }
            }
            AppearanceMsg::SelectIconTheme(selected) => {
                if self.icon_theme != selected {
                    let previous = std::mem::replace(&mut self.icon_theme, selected.clone());
                    match LinomeService::system().and_then(|s| s.set_icon_theme(&selected)) {
                        Ok(()) => apply_live_icon_theme(&selected),
                        Err(e) => {
                            self.icon_theme = previous;
                            self.sync_theme_rows(widgets);
                            let _ = sender.output(format!("Failed to update icon theme: {e}"));
                        }
                    }
                }
            }
            AppearanceMsg::SelectCursorTheme(selected) => {
                if self.cursor_theme != selected {
                    let previous = std::mem::replace(&mut self.cursor_theme, selected.clone());
                    match LinomeService::system().and_then(|s| s.set_cursor_theme(&selected)) {
                        Ok(()) => apply_live_cursor_theme(&selected),
                        Err(e) => {
                            self.cursor_theme = previous;
                            self.sync_theme_rows(widgets);
                            let _ = sender.output(format!("Failed to update cursor theme: {e}"));
                        }
                    }
                }
            }
            AppearanceMsg::RescanThemes => {
                if let Ok(service) = LinomeService::system() {
                    self.available_gtk_themes = service.list_gtk_themes();
                    self.available_icon_themes = service.list_icon_themes();
                    self.available_cursor_themes = service.list_cursor_themes();
                    self.sync_theme_rows(widgets);
                }
            }
            AppearanceMsg::Reload => {
                self.load_current();
                self.sync_accent_swatches();
                if widgets.scheme_row.selected() != self.scheme_index {
                    widgets.scheme_row.set_selected(self.scheme_index);
                }
                self.sync_theme_rows(widgets);
            }
            AppearanceMsg::Apply => {
                let cfg = AppearanceConfig {
                    color_scheme: ColorScheme::ALL
                        .get(self.scheme_index as usize)
                        .copied()
                        .unwrap_or(ColorScheme::Default),
                    accent_color: self.accent_color,
                    gtk_theme: self.gtk_theme.clone(),
                    icon_theme: self.icon_theme.clone(),
                    cursor_theme: self.cursor_theme.clone(),
                };
                match LinomeService::system().and_then(|s| s.set_appearance(&cfg)) {
                    Ok(()) => {
                        apply_live_icon_theme(&cfg.icon_theme);
                        apply_live_cursor_theme(&cfg.cursor_theme);
                        let _ = sender.output("Appearance updated".to_string());
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to update appearance: {e}"));
                    }
                }
            }
        }
        self.update_view(widgets, sender);
    }
}
