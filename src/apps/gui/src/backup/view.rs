use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::LinomeService;
use relm4::prelude::*;

pub(super) fn format_backups_subtitle(backups: &[String]) -> String {
    if backups.is_empty() {
        "No backups available.".to_string()
    } else {
        format!("{} snapshot(s) — latest: {}", backups.len(), backups[0])
    }
}

#[derive(Debug)]
pub enum BackupMsg {
    CreateBackup,
    RestoreLatest,
    Reload,
}

pub struct BackupView {
    backups: Vec<String>,
}

impl BackupView {
    fn load_lists(&mut self) {
        if let Ok(service) = LinomeService::system() {
            self.backups = service.list_backups().unwrap_or_default();
        }
    }
}

#[relm4::component(pub)]
impl Component for BackupView {
    type Init = ();
    type Input = BackupMsg;
    type Output = String;
    type CommandOutput = ();

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Backups",
                set_description: Some("Manage automatic and manual snapshots stored in ~/.local/share/linome/backups/."),

                gtk4::Button {
                    set_label: "Create Manual Backup",
                    add_css_class: "pill",
                    set_halign: gtk4::Align::End,
                    set_margin_top: 12,
                    connect_clicked => BackupMsg::CreateBackup,
                },
                adw::ActionRow {
                    set_title: "Available backups",
                    #[watch]
                    set_subtitle: &format_backups_subtitle(&model.backups),
                    add_suffix = &gtk4::Button {
                        set_label: "Restore Latest",
                        set_valign: gtk4::Align::Center,
                        #[watch]
                        set_sensitive: !model.backups.is_empty(),
                        connect_clicked => BackupMsg::RestoreLatest,
                    }
                },
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = BackupView {
            backups: Vec::new(),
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
            BackupMsg::Reload => self.load_lists(),
            BackupMsg::CreateBackup => {
                match LinomeService::system().and_then(|s| s.create_backup()) {
                    Ok(id) => {
                        self.load_lists();
                        let _ = sender.output(format!("Created backup '{id}'"));
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to create backup: {e}"));
                    }
                }
            }
            BackupMsg::RestoreLatest => {
                if let Some(id) = self.backups.first().cloned() {
                    match LinomeService::system().and_then(|s| s.restore_backup(&id)) {
                        Ok(_) => {
                            let _ = sender.output(format!("Restored backup '{id}'"));
                        }
                        Err(e) => {
                            let _ = sender.output(format!("Failed to restore backup: {e}"));
                        }
                    }
                }
            }
        }
        self.update_view(widgets, sender);
    }
}
