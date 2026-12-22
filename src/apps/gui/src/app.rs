use gtk4::prelude::*;
use libadwaita::prelude::*;
use relm4::prelude::*;

use crate::appearance::{AppearanceMsg, AppearanceView};
use crate::backup::{BackupMsg, BackupView};
use crate::fonts::{FontsMsg, FontsView};
use crate::notifications::{NotificationsMsg, NotificationsView};
use crate::preset::{PresetMsg, PresetView};
use crate::shell::{ShellMsg, ShellView};
use crate::wallpaper::{WallpaperMsg, WallpaperView};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Shell,
    Appearance,
    Wallpaper,
    Fonts,
    Notifications,
    Preset,
    Backup,
}

impl Page {
    pub const ALL: &'static [Page] = &[
        Page::Shell,
        Page::Appearance,
        Page::Wallpaper,
        Page::Fonts,
        Page::Notifications,
        Page::Preset,
        Page::Backup,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::Wallpaper => "Wallpaper",
            Page::Appearance => "Appearance",
            Page::Fonts => "Fonts",
            Page::Shell => "Shell",
            Page::Notifications => "Notifications",
            Page::Preset => "Presets",
            Page::Backup => "Backup",
        }
    }

    pub fn icon_name(self) -> &'static str {
        match self {
            Page::Wallpaper => "preferences-desktop-wallpaper-symbolic",
            Page::Appearance => "applications-graphics-symbolic",
            Page::Fonts => "preferences-desktop-font-symbolic",
            Page::Shell => "preferences-desktop-display-symbolic",
            Page::Notifications => "preferences-system-notifications-symbolic",
            Page::Preset => "document-save-symbolic",
            Page::Backup => "document-open-recent-symbolic",
        }
    }
}

#[derive(Debug)]
pub enum AppMsg {
    SelectPage(Page),
    ShowToast(String),
    ReloadAll,
}

pub struct App {
    active_page: Page,
    toast_overlay: adw::ToastOverlay,
    wallpaper: Controller<WallpaperView>,
    appearance: Controller<AppearanceView>,
    fonts: Controller<FontsView>,
    shell: Controller<ShellView>,
    notifications: Controller<NotificationsView>,
    preset: Controller<PresetView>,
    backup: Controller<BackupView>,
}

#[relm4::component(pub)]
impl SimpleComponent for App {
    type Init = ();
    type Input = AppMsg;
    type Output = ();

    view! {
        adw::ApplicationWindow {
            set_title: Some("Linome"),
            set_default_width: 900,
            set_default_height: 620,

            #[name = "toast_overlay"]
            adw::ToastOverlay {
                adw::NavigationSplitView {
                    #[wrap(Some)]
                    set_sidebar = &adw::NavigationPage {
                        set_title: "Linome",
                        #[wrap(Some)]
                        set_child = &adw::ToolbarView {
                            add_top_bar = &adw::HeaderBar {},
                            #[wrap(Some)]
                            set_content = &gtk4::ListBox {
                                add_css_class: "navigation-sidebar",
                                set_selection_mode: gtk4::SelectionMode::Single,

                                append = &gtk4::ListBoxRow {
                                    #[wrap(Some)]
                                    set_child = &gtk4::Box {
                                        set_spacing: 12,
                                        set_margin_all: 8,
                                        gtk4::Image { set_icon_name: Some(Page::Shell.icon_name()) },
                                        gtk4::Label { set_label: Page::Shell.title(), set_halign: gtk4::Align::Start },
                                    }
                                },
                                append = &gtk4::ListBoxRow {
                                    #[wrap(Some)]
                                    set_child = &gtk4::Box {
                                        set_spacing: 12,
                                        set_margin_all: 8,
                                        gtk4::Image { set_icon_name: Some(Page::Appearance.icon_name()) },
                                        gtk4::Label { set_label: Page::Appearance.title(), set_halign: gtk4::Align::Start },
                                    }
                                },
                                append = &gtk4::ListBoxRow {
                                    #[wrap(Some)]
                                    set_child = &gtk4::Box {
                                        set_spacing: 12,
                                        set_margin_all: 8,
                                        gtk4::Image { set_icon_name: Some(Page::Wallpaper.icon_name()) },
                                        gtk4::Label { set_label: Page::Wallpaper.title(), set_halign: gtk4::Align::Start },
                                    }
                                },
                                append = &gtk4::ListBoxRow {
                                    #[wrap(Some)]
                                    set_child = &gtk4::Box {
                                        set_spacing: 12,
                                        set_margin_all: 8,
                                        gtk4::Image { set_icon_name: Some(Page::Fonts.icon_name()) },
                                        gtk4::Label { set_label: Page::Fonts.title(), set_halign: gtk4::Align::Start },
                                    }
                                },
                                append = &gtk4::ListBoxRow {
                                    #[wrap(Some)]
                                    set_child = &gtk4::Box {
                                        set_spacing: 12,
                                        set_margin_all: 8,
                                        gtk4::Image { set_icon_name: Some(Page::Notifications.icon_name()) },
                                        gtk4::Label { set_label: Page::Notifications.title(), set_halign: gtk4::Align::Start },
                                    }
                                },
                                append = &gtk4::ListBoxRow {
                                    #[wrap(Some)]
                                    set_child = &gtk4::Box {
                                        set_spacing: 12,
                                        set_margin_all: 8,
                                        gtk4::Image { set_icon_name: Some(Page::Preset.icon_name()) },
                                        gtk4::Label { set_label: Page::Preset.title(), set_halign: gtk4::Align::Start },
                                    }
                                },
                                append = &gtk4::ListBoxRow {
                                    #[wrap(Some)]
                                    set_child = &gtk4::Box {
                                        set_spacing: 12,
                                        set_margin_all: 8,
                                        gtk4::Image { set_icon_name: Some(Page::Backup.icon_name()) },
                                        gtk4::Label { set_label: Page::Backup.title(), set_halign: gtk4::Align::Start },
                                    }
                                },

                                connect_row_selected[sender] => move |_, row| {
                                    if let Some(row) = row {
                                        if let Some(page) = Page::ALL.get(row.index() as usize) {
                                            sender.input(AppMsg::SelectPage(*page));
                                        }
                                    }
                                }
                            }
                        }
                    },

                    #[wrap(Some)]
                    set_content = &adw::NavigationPage {
                        #[watch]
                        set_title: model.active_page.title(),
                        #[wrap(Some)]
                        set_child = &adw::ToolbarView {
                            add_top_bar = &adw::HeaderBar {
                                pack_end = &gtk4::Button {
                                    set_icon_name: "view-refresh-symbolic",
                                    set_tooltip_text: Some("Reload settings from system"),
                                    connect_clicked => AppMsg::ReloadAll,
                                }
                            },
                            #[wrap(Some)]
                            set_content = &gtk4::Stack {
                                #[watch]
                                set_visible_child_name: model.active_page.title(),
                                add_titled: (model.shell.widget(), Some(Page::Shell.title()), Page::Shell.title()),
                                add_titled: (model.appearance.widget(), Some(Page::Appearance.title()), Page::Appearance.title()),
                                add_titled: (model.wallpaper.widget(), Some(Page::Wallpaper.title()), Page::Wallpaper.title()),
                                add_titled: (model.fonts.widget(), Some(Page::Fonts.title()), Page::Fonts.title()),
                                add_titled: (model.notifications.widget(), Some(Page::Notifications.title()), Page::Notifications.title()),
                                add_titled: (model.preset.widget(), Some(Page::Preset.title()), Page::Preset.title()),
                                add_titled: (model.backup.widget(), Some(Page::Backup.title()), Page::Backup.title()),
                            }
                        }
                    }
                }
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let wallpaper = WallpaperView::builder()
            .launch(())
            .forward(sender.input_sender(), AppMsg::ShowToast);
        let appearance = AppearanceView::builder()
            .launch(())
            .forward(sender.input_sender(), AppMsg::ShowToast);
        let fonts = FontsView::builder()
            .launch(())
            .forward(sender.input_sender(), AppMsg::ShowToast);
        let shell = ShellView::builder()
            .launch(())
            .forward(sender.input_sender(), AppMsg::ShowToast);
        let notifications = NotificationsView::builder()
            .launch(())
            .forward(sender.input_sender(), AppMsg::ShowToast);
        let preset = PresetView::builder()
            .launch(())
            .forward(sender.input_sender(), AppMsg::ShowToast);
        let backup = BackupView::builder()
            .launch(())
            .forward(sender.input_sender(), AppMsg::ShowToast);

        let model = App {
            active_page: Page::Shell,
            toast_overlay: adw::ToastOverlay::new(),
            wallpaper,
            appearance,
            fonts,
            shell,
            notifications,
            preset,
            backup,
        };

        let widgets = view_output!();
        let mut model = model;
        model.toast_overlay = widgets.toast_overlay.clone();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>) {
        match msg {
            AppMsg::SelectPage(page) => {
                self.active_page = page;
            }
            AppMsg::ShowToast(message) => {
                let toast = adw::Toast::new(&message);
                toast.set_timeout(3);
                self.toast_overlay.add_toast(toast);
            }
            AppMsg::ReloadAll => {
                self.wallpaper.emit(WallpaperMsg::Reload);
                self.appearance.emit(AppearanceMsg::Reload);
                self.fonts.emit(FontsMsg::Reload);
                self.shell.emit(ShellMsg::Reload);
                self.notifications.emit(NotificationsMsg::Reload);
                self.preset.emit(PresetMsg::Reload);
                self.backup.emit(BackupMsg::Reload);
            }
        }
    }
}
