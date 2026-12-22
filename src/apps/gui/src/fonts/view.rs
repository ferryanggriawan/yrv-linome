use std::cell::Cell;
use std::rc::Rc;

use gtk4::pango;
use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::LinomeService;
use relm4::prelude::*;

pub(super) fn parse_font_desc(value: &str) -> Option<pango::FontDescription> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(pango::FontDescription::from_string(trimmed))
    }
}

fn sync_font_button(button: &gtk4::FontDialogButton, value: &str) {
    if let Some(desc) = parse_font_desc(value) {
        button.set_font_desc(&desc);
    }
}

#[derive(Debug)]
pub enum FontsMsg {
    SetInterface(String),
    SetDocument(String),
    SetMonospace(String),
    SetScale(f64),
    Reload,
}

pub struct FontsView {
    interface_font: String,
    document_font: String,
    monospace_font: String,
    scale: f64,
    suppress_signals: Rc<Cell<bool>>,
}

impl FontsView {
    fn load_current(&mut self) {
        if let Ok(service) = LinomeService::system() {
            if let Ok(cfg) = service.get_fonts() {
                self.interface_font = cfg.interface_font;
                self.document_font = cfg.document_font;
                self.monospace_font = cfg.monospace_font;
                self.scale = cfg.text_scaling_factor;
            }
        }
    }

    fn sync_widgets(&self, widgets: &FontsViewWidgets) {
        self.suppress_signals.set(true);
        sync_font_button(&widgets.interface_button, &self.interface_font);
        sync_font_button(&widgets.document_button, &self.document_font);
        sync_font_button(&widgets.monospace_button, &self.monospace_font);
        if (widgets.scale_row.value() - self.scale).abs() > f64::EPSILON {
            widgets.scale_row.set_value(self.scale);
        }
        self.suppress_signals.set(false);
    }
}

#[relm4::component(pub)]
impl Component for FontsView {
    type Init = ();
    type Input = FontsMsg;
    type Output = String;
    type CommandOutput = ();

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Fonts & Scaling",
                set_description: Some("Choose installed desktop fonts and text scaling. Changes apply immediately."),

                #[name = "interface_row"]
                adw::ActionRow {
                    set_title: "Interface font",
                    #[name = "interface_button"]
                    add_suffix = &gtk4::FontDialogButton {
                        set_use_font: true,
                        set_use_size: false,
                        set_valign: gtk4::Align::Center,
                        set_dialog = &gtk4::FontDialog {
                            set_title: "Choose Interface Font",
                        },
                    },
                },
                #[name = "document_row"]
                adw::ActionRow {
                    set_title: "Document font",
                    #[name = "document_button"]
                    add_suffix = &gtk4::FontDialogButton {
                        set_use_font: true,
                        set_use_size: false,
                        set_valign: gtk4::Align::Center,
                        set_dialog = &gtk4::FontDialog {
                            set_title: "Choose Document Font",
                        },
                    },
                },
                #[name = "monospace_row"]
                adw::ActionRow {
                    set_title: "Monospace font",
                    #[name = "monospace_button"]
                    add_suffix = &gtk4::FontDialogButton {
                        set_use_font: true,
                        set_use_size: false,
                        set_valign: gtk4::Align::Center,
                        set_dialog = &gtk4::FontDialog {
                            set_title: "Choose Monospace Font",
                        },
                    },
                },
                #[name = "scale_row"]
                adw::SpinRow {
                    set_title: "Text scaling factor",
                    set_digits: 2,
                    #[wrap(Some)]
                    set_adjustment = &gtk4::Adjustment::new(1.0, 0.5, 3.0, 0.05, 0.1, 0.0),
                },
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = FontsView {
            interface_font: String::new(),
            document_font: String::new(),
            monospace_font: String::new(),
            scale: 1.0,
            suppress_signals: Rc::new(Cell::new(false)),
        };
        model.load_current();
        let widgets = view_output!();

        widgets
            .interface_row
            .set_activatable_widget(Some(&widgets.interface_button));
        widgets
            .document_row
            .set_activatable_widget(Some(&widgets.document_button));
        widgets
            .monospace_row
            .set_activatable_widget(Some(&widgets.monospace_button));

        model.sync_widgets(&widgets);

        {
            let suppress = model.suppress_signals.clone();
            let s = sender.clone();
            widgets.interface_button.connect_font_desc_notify(move |btn| {
                if !suppress.get() {
                    if let Some(desc) = btn.font_desc() {
                        s.input(FontsMsg::SetInterface(desc.to_str().to_string()));
                    }
                }
            });
        }
        {
            let suppress = model.suppress_signals.clone();
            let s = sender.clone();
            widgets.document_button.connect_font_desc_notify(move |btn| {
                if !suppress.get() {
                    if let Some(desc) = btn.font_desc() {
                        s.input(FontsMsg::SetDocument(desc.to_str().to_string()));
                    }
                }
            });
        }
        {
            let suppress = model.suppress_signals.clone();
            let s = sender.clone();
            widgets.monospace_button.connect_font_desc_notify(move |btn| {
                if !suppress.get() {
                    if let Some(desc) = btn.font_desc() {
                        s.input(FontsMsg::SetMonospace(desc.to_str().to_string()));
                    }
                }
            });
        }
        {
            let suppress = model.suppress_signals.clone();
            let s = sender.clone();
            widgets.scale_row.connect_value_notify(move |row| {
                if !suppress.get() {
                    s.input(FontsMsg::SetScale(row.value()));
                }
            });
        }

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
            FontsMsg::SetInterface(selected) => {
                if self.interface_font != selected {
                    let previous = std::mem::replace(&mut self.interface_font, selected.clone());
                    if let Err(e) =
                        LinomeService::system().and_then(|s| s.set_interface_font(&selected))
                    {
                        self.interface_font = previous;
                        self.sync_widgets(widgets);
                        let _ = sender.output(format!("Failed to update interface font: {e}"));
                    }
                }
            }
            FontsMsg::SetDocument(selected) => {
                if self.document_font != selected {
                    let previous = std::mem::replace(&mut self.document_font, selected.clone());
                    if let Err(e) =
                        LinomeService::system().and_then(|s| s.set_document_font(&selected))
                    {
                        self.document_font = previous;
                        self.sync_widgets(widgets);
                        let _ = sender.output(format!("Failed to update document font: {e}"));
                    }
                }
            }
            FontsMsg::SetMonospace(selected) => {
                if self.monospace_font != selected {
                    let previous = std::mem::replace(&mut self.monospace_font, selected.clone());
                    if let Err(e) =
                        LinomeService::system().and_then(|s| s.set_monospace_font(&selected))
                    {
                        self.monospace_font = previous;
                        self.sync_widgets(widgets);
                        let _ = sender.output(format!("Failed to update monospace font: {e}"));
                    }
                }
            }
            FontsMsg::SetScale(value) => {
                let rounded = (value * 100.0).round() / 100.0;
                if (self.scale - rounded).abs() > 1e-6 {
                    let previous = self.scale;
                    self.scale = rounded;
                    if let Err(e) =
                        LinomeService::system().and_then(|s| s.set_text_scaling_factor(rounded))
                    {
                        self.scale = previous;
                        self.sync_widgets(widgets);
                        let _ = sender
                            .output(format!("Failed to update text scaling factor: {e}"));
                    }
                }
            }
            FontsMsg::Reload => {
                self.load_current();
                self.sync_widgets(widgets);
            }
        }
        self.update_view(widgets, sender);
    }
}
