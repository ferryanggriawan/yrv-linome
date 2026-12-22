use gtk4::prelude::*;
use libadwaita::prelude::*;
use relm4::prelude::*;

use crate::appearance::{AppearanceMsg, AppearanceView};
use crate::backup::{BackupMsg, BackupView};
use crate::fonts::{FontsMsg, FontsView};
use crate::notifications::{NotificationsMsg, NotificationsView};
use crate::preset::{PresetMsg, PresetView};
use crate::shell::{ShellMsg, ShellView};
use crate::startup::{StartupMsg, StartupView};
use crate::wallpaper::{WallpaperMsg, WallpaperView};
use crate::windows::{WindowsMsg, WindowsView};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Shell,
    Appearance,
    Windows,
    Wallpaper,
    Fonts,
    Notifications,
    Startup,
    Preset,
    Backup,
}

impl Page {
    pub const ALL: &'static [Page] = &[
        Page::Shell,
        Page::Appearance,
        Page::Windows,
        Page::Wallpaper,
        Page::Fonts,
        Page::Notifications,
        Page::Startup,
        Page::Preset,
        Page::Backup,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::Wallpaper => "Wallpaper",
            Page::Appearance => "Appearance",
            Page::Windows => "Windows",
            Page::Fonts => "Fonts",
            Page::Shell => "Shell",
            Page::Notifications => "Notifications",
            Page::Startup => "Startup",
            Page::Preset => "Presets",
            Page::Backup => "Backup",
        }
    }

    pub fn icon_name(self) -> &'static str {
        match self {
            Page::Wallpaper => "preferences-desktop-wallpaper-symbolic",
            Page::Appearance => "preferences-desktop-appearance-symbolic",
            Page::Windows => "focus-windows-symbolic",
            Page::Fonts => "preferences-desktop-font-symbolic",
            Page::Shell => "user-desktop-symbolic",
            Page::Notifications => "preferences-system-notifications-symbolic",
            Page::Startup => "preferences-desktop-apps-symbolic",
            Page::Preset => "user-bookmarks-symbolic",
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
    windows: Controller<WindowsView>,
    fonts: Controller<FontsView>,
    shell: Controller<ShellView>,
    notifications: Controller<NotificationsView>,
    startup: Controller<StartupView>,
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
                            #[name = "sidebar_list"]
                            #[wrap(Some)]
                            set_content = &gtk4::ListBox {
                                add_css_class: "navigation-sidebar",
                                set_selection_mode: gtk4::SelectionMode::Single,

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
                                add_titled: (model.windows.widget(), Some(Page::Windows.title()), Page::Windows.title()),
                                add_titled: (model.wallpaper.widget(), Some(Page::Wallpaper.title()), Page::Wallpaper.title()),
                                add_titled: (model.fonts.widget(), Some(Page::Fonts.title()), Page::Fonts.title()),
                                add_titled: (model.notifications.widget(), Some(Page::Notifications.title()), Page::Notifications.title()),
                                add_titled: (model.startup.widget(), Some(Page::Startup.title()), Page::Startup.title()),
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
        let windows = WindowsView::builder()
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
        let startup = StartupView::builder()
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
            windows,
            fonts,
            shell,
            notifications,
            startup,
            preset,
            backup,
        };

        let widgets = view_output!();
        for page in Page::ALL {
            let row_box = gtk4::Box::builder()
                .orientation(gtk4::Orientation::Horizontal)
                .spacing(12)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(8)
                .margin_end(8)
                .build();
            let icon = gtk4::Image::from_icon_name(page.icon_name());
            icon.set_pixel_size(16);
            let label = gtk4::Label::builder()
                .label(page.title())
                .halign(gtk4::Align::Start)
                .build();
            row_box.append(&icon);
            row_box.append(&label);
            let row = gtk4::ListBoxRow::builder().child(&row_box).build();
            widgets.sidebar_list.append(&row);
        }
        if let Some(first) = widgets.sidebar_list.row_at_index(0) {
            widgets.sidebar_list.select_row(Some(&first));
        }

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
                self.windows.emit(WindowsMsg::Reload);
                self.fonts.emit(FontsMsg::Reload);
                self.shell.emit(ShellMsg::Reload);
                self.notifications.emit(NotificationsMsg::Reload);
                self.startup.emit(StartupMsg::Reload);
                self.preset.emit(PresetMsg::Reload);
                self.backup.emit(BackupMsg::Reload);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::Page;

    #[test]
    fn sidebar_icons_are_unique_symbolic_names() {
        let mut seen = HashSet::new();
        for page in Page::ALL {
            let icon = page.icon_name();
            assert!(!icon.is_empty(), "{:?} icon must not be empty", page);
            assert!(
                icon.ends_with("-symbolic"),
                "{:?} icon '{icon}' should end with -symbolic",
                page
            );
            assert!(
                seen.insert(icon),
                "duplicate sidebar icon '{icon}' for {:?}",
                page
            );
        }
    }
}
