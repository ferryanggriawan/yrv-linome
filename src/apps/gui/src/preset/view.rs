use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::LinomeService;
use relm4::prelude::*;

pub(super) fn format_presets_subtitle(presets: &[String]) -> String {
    if presets.is_empty() {
        "No presets saved yet.".to_string()
    } else {
        presets.join(", ")
    }
}

#[derive(Debug)]
pub enum PresetMsg {
    SetNewPresetName(String),
    SavePreset,
    Reload,
}

pub struct PresetView {
    new_preset_name: String,
    presets: Vec<String>,
}

impl PresetView {
    fn load_lists(&mut self) {
        if let Ok(service) = LinomeService::system() {
            self.presets = service.list_presets().unwrap_or_default();
        }
    }
}

#[relm4::component(pub)]
impl Component for PresetView {
    type Init = ();
    type Input = PresetMsg;
    type Output = String;
    type CommandOutput = ();

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Presets",
                set_description: Some("Save your current appearance as a TOML preset. Applying a preset automatically creates a backup first."),

                #[name = "preset_name_row"]
                adw::EntryRow {
                    set_title: "New preset name",
                    set_text: &model.new_preset_name,
                    connect_changed[sender] => move |entry| {
                        sender.input(PresetMsg::SetNewPresetName(entry.text().to_string()));
                    }
                },
                gtk4::Button {
                    set_label: "Save Current Setup as Preset",
                    add_css_class: "suggested-action",
                    add_css_class: "pill",
                    set_halign: gtk4::Align::End,
                    set_margin_top: 12,
                    connect_clicked => PresetMsg::SavePreset,
                },
                adw::ActionRow {
                    set_title: "Saved presets",
                    #[watch]
                    set_subtitle: &format_presets_subtitle(&model.presets),
                },
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = PresetView {
            new_preset_name: String::new(),
            presets: Vec::new(),
        };
        model.load_lists();
        let widgets = view_output!();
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
            PresetMsg::SetNewPresetName(v) => self.new_preset_name = v,
            PresetMsg::Reload => self.load_lists(),
            PresetMsg::SavePreset => {
                let name = self.new_preset_name.trim().to_string();
                match LinomeService::system().and_then(|s| s.save_preset(&name)) {
                    Ok(_) => {
                        self.new_preset_name.clear();
                        if widgets.preset_name_row.text() != "" {
                            widgets.preset_name_row.set_text("");
                        }
                        self.load_lists();
                        let _ = sender.output(format!("Saved preset '{name}'"));
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to save preset: {e}"));
                    }
                }
            }
        }
        self.update_view(widgets, sender);
    }
}
