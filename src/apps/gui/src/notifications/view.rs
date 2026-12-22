use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::{LinomeService, NotificationsConfig};
use relm4::prelude::*;

#[derive(Debug)]
pub enum NotificationsMsg {
    SetBanners(bool),
    SetLockScreen(bool),
    Apply,
    Reload,
}

pub struct NotificationsView {
    pub(super) show_banners: bool,
    pub(super) show_in_lock_screen: bool,
}

impl NotificationsView {
    pub(super) fn to_config(&self) -> NotificationsConfig {
        NotificationsConfig {
            show_banners: self.show_banners,
            show_in_lock_screen: self.show_in_lock_screen,
        }
    }

    fn load_current(&mut self) {
        if let Ok(service) = LinomeService::system() {
            if let Ok(cfg) = service.get_notifications() {
                self.show_banners = cfg.show_banners;
                self.show_in_lock_screen = cfg.show_in_lock_screen;
            }
        }
    }
}

#[relm4::component(pub)]
impl Component for NotificationsView {
    type Init = ();
    type Input = NotificationsMsg;
    type Output = String;
    type CommandOutput = ();

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Notifications",
                set_description: Some("Control GNOME notification banner and lock screen visibility."),

                #[name = "banners_row"]
                adw::SwitchRow {
                    set_title: "Show notification banners",
                    set_active: model.show_banners,
                    connect_active_notify[sender] => move |row| {
                        sender.input(NotificationsMsg::SetBanners(row.is_active()));
                    }
                },
                #[name = "lock_screen_row"]
                adw::SwitchRow {
                    set_title: "Show notifications on lock screen",
                    set_active: model.show_in_lock_screen,
                    connect_active_notify[sender] => move |row| {
                        sender.input(NotificationsMsg::SetLockScreen(row.is_active()));
                    }
                },
            },
            adw::PreferencesGroup {
                gtk4::Button {
                    set_label: "Apply Notifications",
                    add_css_class: "suggested-action",
                    add_css_class: "pill",
                    set_halign: gtk4::Align::End,
                    connect_clicked => NotificationsMsg::Apply,
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = NotificationsView {
            show_banners: true,
            show_in_lock_screen: true,
        };
        model.load_current();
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
            NotificationsMsg::SetBanners(v) => self.show_banners = v,
            NotificationsMsg::SetLockScreen(v) => self.show_in_lock_screen = v,
            NotificationsMsg::Reload => {
                self.load_current();
                if widgets.banners_row.is_active() != self.show_banners {
                    widgets.banners_row.set_active(self.show_banners);
                }
                if widgets.lock_screen_row.is_active() != self.show_in_lock_screen {
                    widgets
                        .lock_screen_row
                        .set_active(self.show_in_lock_screen);
                }
            }
            NotificationsMsg::Apply => {
                let cfg = self.to_config();
                match LinomeService::system().and_then(|s| s.set_notifications(&cfg)) {
                    Ok(()) => {
                        let _ = sender.output("Notification settings updated".to_string());
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to update notifications: {e}"));
                    }
                }
            }
        }
        self.update_view(widgets, sender);
    }
}
