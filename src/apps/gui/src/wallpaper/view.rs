use std::path::{Path, PathBuf};

use gtk4::prelude::*;
use libadwaita::prelude::*;
use linome_core::{
    LinomeService, PictureOption, RotationOrder, WallhavenCategory, WallhavenMinResolution,
    WallhavenSorting, WallpaperConfig, WallpaperRotateConfig, WallpaperSyncConfig,
    WallpaperSyncReport, WallpaperSyncSource,
};
use relm4::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum FolderPickerTarget {
    Wallpaper,
    Download,
}

#[derive(Debug)]
pub enum WallpaperMsg {
    SetWallpaperPath(String),
    SetModeIndex(u32),
    SetRotateEnabled(bool),
    SetRotateInterval(u32),
    SetRotateOrderIndex(u32),
    NextWallpaper,
    Apply,
    PickFolder(FolderPickerTarget),
    FolderPicked(FolderPickerTarget, String),
    SetSyncEnabled(bool),
    SetSyncSourceIndex(u32),
    SetSyncWallhavenQuery(String),
    SetSyncWallhavenSortingIndex(u32),
    SetSyncWallhavenCategoryIndex(u32),
    SetSyncWallhavenMinResIndex(u32),
    SetSyncCustomUrl(String),
    SetSyncAllowInsecureHttp(bool),
    SetSyncDir(String),
    SetSyncPerDay(u32),
    SetSyncRetention(u32),
    SaveSync,
    SyncNow,
    Reload,
}

pub struct WallpaperView {
    wallpaper_path: String,
    mode_index: u32,
    rotate_cfg: WallpaperRotateConfig,
    sync_cfg: WallpaperSyncConfig,
    syncing: bool,
}

pub(super) fn mode_index_from(mode: PictureOption) -> u32 {
    PictureOption::ALL
        .iter()
        .position(|m| *m == mode)
        .unwrap_or(5) as u32
}

pub(super) fn mode_from_index(idx: u32) -> PictureOption {
    PictureOption::ALL
        .get(idx as usize)
        .copied()
        .unwrap_or(PictureOption::Zoom)
}

pub(super) fn order_index_from(order: RotationOrder) -> u32 {
    match order {
        RotationOrder::Random => 0,
        RotationOrder::Sequential => 1,
    }
}

pub(super) fn order_from_index(idx: u32) -> RotationOrder {
    match idx {
        1 => RotationOrder::Sequential,
        _ => RotationOrder::Random,
    }
}

pub(super) fn sync_source_index_from(source: WallpaperSyncSource) -> u32 {
    match source {
        WallpaperSyncSource::Wallhaven => 0,
        WallpaperSyncSource::Custom => 1,
    }
}

pub(super) fn sync_source_from_index(idx: u32) -> WallpaperSyncSource {
    match idx {
        1 => WallpaperSyncSource::Custom,
        _ => WallpaperSyncSource::Wallhaven,
    }
}

pub(super) fn wallhaven_sorting_index_from(sorting: WallhavenSorting) -> u32 {
    match sorting {
        WallhavenSorting::Toplist => 0,
        WallhavenSorting::Latest => 1,
        WallhavenSorting::Random => 2,
        WallhavenSorting::Favorites => 3,
    }
}

pub(super) fn wallhaven_sorting_from_index(idx: u32) -> WallhavenSorting {
    match idx {
        1 => WallhavenSorting::Latest,
        2 => WallhavenSorting::Random,
        3 => WallhavenSorting::Favorites,
        _ => WallhavenSorting::Toplist,
    }
}

pub(super) fn wallhaven_category_index_from(category: WallhavenCategory) -> u32 {
    match category {
        WallhavenCategory::General => 0,
        WallhavenCategory::Anime => 1,
        WallhavenCategory::People => 2,
        WallhavenCategory::All => 3,
    }
}

pub(super) fn wallhaven_category_from_index(idx: u32) -> WallhavenCategory {
    match idx {
        1 => WallhavenCategory::Anime,
        2 => WallhavenCategory::People,
        3 => WallhavenCategory::All,
        _ => WallhavenCategory::General,
    }
}

pub(super) fn wallhaven_min_res_index_from(res: WallhavenMinResolution) -> u32 {
    match res {
        WallhavenMinResolution::Any => 0,
        WallhavenMinResolution::Fhd1080p => 1,
        WallhavenMinResolution::Qhd1440p => 2,
        WallhavenMinResolution::Uhd4k => 3,
    }
}

pub(super) fn wallhaven_min_res_from_index(idx: u32) -> WallhavenMinResolution {
    match idx {
        0 => WallhavenMinResolution::Any,
        2 => WallhavenMinResolution::Qhd1440p,
        3 => WallhavenMinResolution::Uhd4k,
        _ => WallhavenMinResolution::Fhd1080p,
    }
}

impl WallpaperView {
    fn load_current(&mut self) {
        if let Ok(service) = LinomeService::system() {
            if let Ok(rotate_cfg) = service.get_wallpaper_rotate_config() {
                self.rotate_cfg = rotate_cfg;
            }
            if let Ok(cfg) = service.get_wallpaper() {
                self.mode_index = mode_index_from(cfg.picture_options);
                if self.rotate_cfg.enabled || (cfg.picture_uri.is_empty() && cfg.picture_uri_dark.is_empty()) {
                    self.wallpaper_path = self.rotate_cfg.folder.to_string_lossy().to_string();
                } else if !cfg.picture_uri.is_empty() {
                    self.wallpaper_path = cfg.picture_uri;
                } else {
                    self.wallpaper_path = cfg.picture_uri_dark;
                }
            }
            if let Ok(sync_cfg) = service.get_wallpaper_sync_config() {
                self.sync_cfg = sync_cfg;
            }
        }
    }
}

#[relm4::component(pub)]
impl Component for WallpaperView {
    type Init = ();
    type Input = WallpaperMsg;
    type Output = String;
    type CommandOutput = std::result::Result<WallpaperSyncReport, String>;

    view! {
        adw::PreferencesPage {
            adw::PreferencesGroup {
                set_title: "Desktop Background",
                set_description: Some("Pick a wallpaper folder for rotation, or enter a single image path / file:// URI."),

                #[name = "wallpaper_row"]
                adw::EntryRow {
                    set_title: "Wallpaper folder",
                    set_text: &model.wallpaper_path,
                    connect_changed[sender] => move |entry| {
                        sender.input(WallpaperMsg::SetWallpaperPath(entry.text().to_string()));
                    },
                    add_suffix = &gtk4::Button {
                        set_icon_name: "folder-open-symbolic",
                        set_tooltip_text: Some("Pick folder"),
                        set_valign: gtk4::Align::Center,
                        add_css_class: "flat",
                        connect_clicked => WallpaperMsg::PickFolder(FolderPickerTarget::Wallpaper),
                    },
                },
                #[name = "rotate_enabled_row"]
                adw::SwitchRow {
                    set_title: "Enable folder rotation",
                    set_active: model.rotate_cfg.enabled,
                    connect_active_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetRotateEnabled(row.is_active()));
                    }
                },
                #[name = "rotate_interval_row"]
                adw::SpinRow {
                    set_title: "Rotation interval (minutes)",
                    set_digits: 0,
                    #[wrap(Some)]
                    set_adjustment = &gtk4::Adjustment::new(30.0, 1.0, 1440.0, 1.0, 15.0, 0.0),
                    set_value: f64::from(model.rotate_cfg.interval_minutes),
                    connect_value_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetRotateInterval(row.value().round() as u32));
                    }
                },
                #[name = "rotate_order_row"]
                adw::ComboRow {
                    set_title: "Rotation order",
                    set_model: Some(&gtk4::StringList::new(&["Random", "Sequential"])),
                    set_selected: order_index_from(model.rotate_cfg.order),
                    connect_selected_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetRotateOrderIndex(row.selected()));
                    }
                },
                #[name = "mode_row"]
                adw::ComboRow {
                    set_title: "Picture mode",
                    set_model: Some(&gtk4::StringList::new(&[
                        "none", "wallpaper", "centered", "scaled", "stretched", "zoom", "spanned",
                    ])),
                    set_selected: model.mode_index,
                    connect_selected_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetModeIndex(row.selected()));
                    }
                },
                gtk4::Box {
                    set_orientation: gtk4::Orientation::Horizontal,
                    set_spacing: 12,
                    set_halign: gtk4::Align::End,
                    set_margin_top: 12,

                    gtk4::Button {
                        set_label: "Next Wallpaper",
                        add_css_class: "pill",
                        connect_clicked => WallpaperMsg::NextWallpaper,
                    },
                    gtk4::Button {
                        set_label: "Apply Wallpaper",
                        add_css_class: "suggested-action",
                        add_css_class: "pill",
                        connect_clicked => WallpaperMsg::Apply,
                    }
                }
            },
            adw::PreferencesGroup {
                set_title: "Auto-Download Wallpapers",
                set_description: Some("Automatically download wallpapers to a folder daily and prune old files."),

                #[name = "sync_enabled_row"]
                adw::SwitchRow {
                    set_title: "Enable daily auto-download",
                    set_active: model.sync_cfg.enabled,
                    connect_active_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncEnabled(row.is_active()));
                    }
                },
                #[name = "sync_source_row"]
                adw::ComboRow {
                    set_title: "Source",
                    set_model: Some(&gtk4::StringList::new(&["Wallhaven", "Custom URL"])),
                    set_selected: sync_source_index_from(model.sync_cfg.source),
                    connect_selected_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncSourceIndex(row.selected()));
                    }
                },
                #[name = "sync_wh_query_row"]
                adw::EntryRow {
                    set_title: "Search query (optional)",
                    set_text: &model.sync_cfg.wallhaven_query,
                    #[watch]
                    set_visible: model.sync_cfg.source == WallpaperSyncSource::Wallhaven,
                    connect_changed[sender] => move |entry| {
                        sender.input(WallpaperMsg::SetSyncWallhavenQuery(entry.text().to_string()));
                    }
                },
                #[name = "sync_wh_sorting_row"]
                adw::ComboRow {
                    set_title: "Sorting",
                    set_model: Some(&gtk4::StringList::new(&[
                        "Toplist",
                        "Latest",
                        "Random",
                        "Favorites",
                    ])),
                    set_selected: wallhaven_sorting_index_from(model.sync_cfg.wallhaven_sorting),
                    #[watch]
                    set_visible: model.sync_cfg.source == WallpaperSyncSource::Wallhaven,
                    connect_selected_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncWallhavenSortingIndex(row.selected()));
                    }
                },
                #[name = "sync_wh_category_row"]
                adw::ComboRow {
                    set_title: "Category",
                    set_model: Some(&gtk4::StringList::new(&[
                        "General",
                        "Anime",
                        "People",
                        "All",
                    ])),
                    set_selected: wallhaven_category_index_from(model.sync_cfg.wallhaven_category),
                    #[watch]
                    set_visible: model.sync_cfg.source == WallpaperSyncSource::Wallhaven,
                    connect_selected_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncWallhavenCategoryIndex(row.selected()));
                    }
                },
                #[name = "sync_wh_min_res_row"]
                adw::ComboRow {
                    set_title: "Minimum resolution",
                    set_model: Some(&gtk4::StringList::new(&[
                        "Any",
                        "1080p (1920x1080)",
                        "1440p (2560x1440)",
                        "4K (3840x2160)",
                    ])),
                    set_selected: wallhaven_min_res_index_from(model.sync_cfg.wallhaven_min_resolution),
                    #[watch]
                    set_visible: model.sync_cfg.source == WallpaperSyncSource::Wallhaven,
                    connect_selected_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncWallhavenMinResIndex(row.selected()));
                    }
                },
                #[name = "sync_custom_url_row"]
                adw::EntryRow {
                    set_title: "Custom URL",
                    set_text: &model.sync_cfg.custom_url,
                    #[watch]
                    set_visible: model.sync_cfg.source == WallpaperSyncSource::Custom,
                    connect_changed[sender] => move |entry| {
                        sender.input(WallpaperMsg::SetSyncCustomUrl(entry.text().to_string()));
                    }
                },
                #[name = "sync_allow_http_row"]
                adw::SwitchRow {
                    set_title: "Allow insecure HTTP",
                    set_subtitle: "Not recommended: permits unencrypted http:// custom URLs",
                    set_active: model.sync_cfg.allow_insecure_http,
                    #[watch]
                    set_visible: model.sync_cfg.source == WallpaperSyncSource::Custom,
                    connect_active_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncAllowInsecureHttp(row.is_active()));
                    }
                },
                #[name = "sync_dir_row"]
                adw::EntryRow {
                    set_title: "Download folder",
                    set_text: &model.sync_cfg.download_dir.to_string_lossy(),
                    connect_changed[sender] => move |entry| {
                        sender.input(WallpaperMsg::SetSyncDir(entry.text().to_string()));
                    },
                    add_suffix = &gtk4::Button {
                        set_icon_name: "folder-open-symbolic",
                        set_tooltip_text: Some("Pick folder"),
                        set_valign: gtk4::Align::Center,
                        add_css_class: "flat",
                        connect_clicked => WallpaperMsg::PickFolder(FolderPickerTarget::Download),
                    },
                },
                #[name = "sync_per_day_row"]
                adw::SpinRow {
                    set_title: "Images per day",
                    set_digits: 0,
                    #[wrap(Some)]
                    set_adjustment = &gtk4::Adjustment::new(3.0, 1.0, 50.0, 1.0, 5.0, 0.0),
                    set_value: f64::from(model.sync_cfg.images_per_day),
                    connect_value_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncPerDay(row.value().round() as u32));
                    }
                },
                #[name = "sync_retention_row"]
                adw::SpinRow {
                    set_title: "Auto-delete after (days)",
                    set_subtitle: "0 disables automatic deletion",
                    set_digits: 0,
                    #[wrap(Some)]
                    set_adjustment = &gtk4::Adjustment::new(7.0, 0.0, 365.0, 1.0, 7.0, 0.0),
                    set_value: f64::from(model.sync_cfg.retention_days),
                    connect_value_notify[sender] => move |row| {
                        sender.input(WallpaperMsg::SetSyncRetention(row.value().round() as u32));
                    }
                },
                gtk4::Box {
                    set_orientation: gtk4::Orientation::Horizontal,
                    set_spacing: 12,
                    set_halign: gtk4::Align::End,
                    set_margin_top: 12,

                    gtk4::Button {
                        set_label: "Download Now",
                        add_css_class: "pill",
                        #[watch]
                        set_sensitive: !model.syncing,
                        connect_clicked => WallpaperMsg::SyncNow,
                    },
                    gtk4::Button {
                        set_label: "Save Auto-Download",
                        add_css_class: "suggested-action",
                        add_css_class: "pill",
                        connect_clicked => WallpaperMsg::SaveSync,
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
        let mut model = WallpaperView {
            wallpaper_path: String::new(),
            mode_index: 5,
            rotate_cfg: WallpaperRotateConfig::default(),
            sync_cfg: WallpaperSyncConfig::default(),
            syncing: false,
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
        root: &Self::Root,
    ) {
        match msg {
            WallpaperMsg::SetWallpaperPath(v) => {
                self.wallpaper_path = v.clone();
                if Path::new(v.trim()).is_dir() {
                    self.rotate_cfg.folder = PathBuf::from(v.trim());
                }
            }
            WallpaperMsg::SetModeIndex(idx) => self.mode_index = idx,
            WallpaperMsg::SetRotateEnabled(v) => self.rotate_cfg.enabled = v,
            WallpaperMsg::SetRotateInterval(v) => {
                self.rotate_cfg.interval_minutes = v.clamp(1, 1440);
            }
            WallpaperMsg::SetRotateOrderIndex(idx) => {
                self.rotate_cfg.order = order_from_index(idx);
            }
            WallpaperMsg::PickFolder(target) => {
                let (title, initial_str) = match target {
                    FolderPickerTarget::Wallpaper => {
                        ("Select Wallpaper Folder", self.wallpaper_path.clone())
                    }
                    FolderPickerTarget::Download => (
                        "Select Download Folder",
                        self.sync_cfg.download_dir.to_string_lossy().to_string(),
                    ),
                };

                let dialog = gtk4::FileDialog::builder()
                    .title(title)
                    .modal(true)
                    .build();

                let initial_path = Path::new(initial_str.trim());
                if initial_path.is_dir() {
                    let file = gtk4::gio::File::for_path(initial_path);
                    dialog.set_initial_folder(Some(&file));
                }

                let parent = root.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
                let input_sender = sender.input_sender().clone();
                dialog.select_folder(
                    parent.as_ref(),
                    gtk4::gio::Cancellable::NONE,
                    move |result| {
                        if let Ok(file) = result {
                            if let Some(path) = file.path() {
                                let _ = input_sender.send(WallpaperMsg::FolderPicked(
                                    target,
                                    path.to_string_lossy().to_string(),
                                ));
                            }
                        }
                    },
                );
            }
            WallpaperMsg::FolderPicked(target, path) => match target {
                FolderPickerTarget::Wallpaper => {
                    self.wallpaper_path = path.clone();
                    self.rotate_cfg.folder = PathBuf::from(&path);
                    if widgets.wallpaper_row.text() != path.as_str() {
                        widgets.wallpaper_row.set_text(&path);
                    }
                }
                FolderPickerTarget::Download => {
                    self.sync_cfg.download_dir = PathBuf::from(&path);
                    if widgets.sync_dir_row.text() != path.as_str() {
                        widgets.sync_dir_row.set_text(&path);
                    }
                }
            },
            WallpaperMsg::SetSyncEnabled(v) => self.sync_cfg.enabled = v,
            WallpaperMsg::SetSyncSourceIndex(idx) => {
                self.sync_cfg.source = sync_source_from_index(idx);
            }
            WallpaperMsg::SetSyncWallhavenQuery(v) => self.sync_cfg.wallhaven_query = v,
            WallpaperMsg::SetSyncWallhavenSortingIndex(idx) => {
                self.sync_cfg.wallhaven_sorting = wallhaven_sorting_from_index(idx);
            }
            WallpaperMsg::SetSyncWallhavenCategoryIndex(idx) => {
                self.sync_cfg.wallhaven_category = wallhaven_category_from_index(idx);
            }
            WallpaperMsg::SetSyncWallhavenMinResIndex(idx) => {
                self.sync_cfg.wallhaven_min_resolution = wallhaven_min_res_from_index(idx);
            }
            WallpaperMsg::SetSyncCustomUrl(v) => self.sync_cfg.custom_url = v,
            WallpaperMsg::SetSyncAllowInsecureHttp(v) => self.sync_cfg.allow_insecure_http = v,
            WallpaperMsg::SetSyncDir(v) => self.sync_cfg.download_dir = PathBuf::from(v),
            WallpaperMsg::SetSyncPerDay(v) => self.sync_cfg.images_per_day = v.clamp(1, 50),
            WallpaperMsg::SetSyncRetention(v) => self.sync_cfg.retention_days = v.clamp(0, 365),
            WallpaperMsg::Reload => {
                self.load_current();
                if widgets.wallpaper_row.text() != self.wallpaper_path.as_str() {
                    widgets.wallpaper_row.set_text(&self.wallpaper_path);
                }
                if widgets.rotate_enabled_row.is_active() != self.rotate_cfg.enabled {
                    widgets.rotate_enabled_row.set_active(self.rotate_cfg.enabled);
                }
                widgets
                    .rotate_interval_row
                    .set_value(f64::from(self.rotate_cfg.interval_minutes));
                let order_idx = order_index_from(self.rotate_cfg.order);
                if widgets.rotate_order_row.selected() != order_idx {
                    widgets.rotate_order_row.set_selected(order_idx);
                }
                if widgets.mode_row.selected() != self.mode_index {
                    widgets.mode_row.set_selected(self.mode_index);
                }
                if widgets.sync_enabled_row.is_active() != self.sync_cfg.enabled {
                    widgets.sync_enabled_row.set_active(self.sync_cfg.enabled);
                }
                let source_idx = sync_source_index_from(self.sync_cfg.source);
                if widgets.sync_source_row.selected() != source_idx {
                    widgets.sync_source_row.set_selected(source_idx);
                }
                if widgets.sync_wh_query_row.text() != self.sync_cfg.wallhaven_query.as_str() {
                    widgets
                        .sync_wh_query_row
                        .set_text(&self.sync_cfg.wallhaven_query);
                }
                let sorting_idx = wallhaven_sorting_index_from(self.sync_cfg.wallhaven_sorting);
                if widgets.sync_wh_sorting_row.selected() != sorting_idx {
                    widgets.sync_wh_sorting_row.set_selected(sorting_idx);
                }
                let category_idx = wallhaven_category_index_from(self.sync_cfg.wallhaven_category);
                if widgets.sync_wh_category_row.selected() != category_idx {
                    widgets.sync_wh_category_row.set_selected(category_idx);
                }
                let min_res_idx =
                    wallhaven_min_res_index_from(self.sync_cfg.wallhaven_min_resolution);
                if widgets.sync_wh_min_res_row.selected() != min_res_idx {
                    widgets.sync_wh_min_res_row.set_selected(min_res_idx);
                }
                if widgets.sync_custom_url_row.text() != self.sync_cfg.custom_url.as_str() {
                    widgets
                        .sync_custom_url_row
                        .set_text(&self.sync_cfg.custom_url);
                }
                if widgets.sync_allow_http_row.is_active() != self.sync_cfg.allow_insecure_http {
                    widgets
                        .sync_allow_http_row
                        .set_active(self.sync_cfg.allow_insecure_http);
                }
                let dir_str = self.sync_cfg.download_dir.to_string_lossy().to_string();
                if widgets.sync_dir_row.text() != dir_str.as_str() {
                    widgets.sync_dir_row.set_text(&dir_str);
                }
                widgets
                    .sync_per_day_row
                    .set_value(f64::from(self.sync_cfg.images_per_day));
                widgets
                    .sync_retention_row
                    .set_value(f64::from(self.sync_cfg.retention_days));
            }
            WallpaperMsg::NextWallpaper => {
                if Path::new(self.wallpaper_path.trim()).is_dir() {
                    self.rotate_cfg.folder = PathBuf::from(self.wallpaper_path.trim());
                }
                let result = LinomeService::system().and_then(|s| {
                    s.save_wallpaper_rotate_config(&self.rotate_cfg)?;
                    let applied = s.rotate_wallpaper()?;
                    let mode = mode_from_index(self.mode_index);
                    let applied_str = applied.to_string_lossy().to_string();
                    s.set_wallpaper(&WallpaperConfig {
                        picture_uri: applied_str.clone(),
                        picture_uri_dark: applied_str,
                        picture_options: mode,
                    })?;
                    Ok(applied)
                });
                match result {
                    Ok(path) => {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.display().to_string());
                        self.rotate_cfg.last_applied = Some(path);
                        let _ = sender.output(format!("Applied wallpaper: {name}"));
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to rotate wallpaper: {e}"));
                    }
                }
            }
            WallpaperMsg::Apply => {
                let trimmed = self.wallpaper_path.trim();
                let mode = mode_from_index(self.mode_index);
                if Path::new(trimmed).is_dir() {
                    self.rotate_cfg.folder = PathBuf::from(trimmed);
                    let result = LinomeService::system().and_then(|s| {
                        s.save_wallpaper_rotate_config(&self.rotate_cfg)?;
                        let applied = s.rotate_wallpaper()?;
                        let applied_str = applied.to_string_lossy().to_string();
                        s.set_wallpaper(&WallpaperConfig {
                            picture_uri: applied_str.clone(),
                            picture_uri_dark: applied_str,
                            picture_options: mode,
                        })?;
                        Ok(applied)
                    });
                    match result {
                        Ok(path) => {
                            let name = path
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| path.display().to_string());
                            self.rotate_cfg.last_applied = Some(path);
                            let state = if self.rotate_cfg.enabled {
                                "enabled"
                            } else {
                                "disabled"
                            };
                            let _ = sender.output(format!(
                                "Applied '{name}' (rotation timer {state})"
                            ));
                        }
                        Err(e) => {
                            let _ = sender.output(format!("Failed to apply folder wallpaper: {e}"));
                        }
                    }
                } else {
                    let cfg = WallpaperConfig {
                        picture_uri: trimmed.to_string(),
                        picture_uri_dark: trimmed.to_string(),
                        picture_options: mode,
                    };
                    let result = LinomeService::system().and_then(|s| {
                        s.save_wallpaper_rotate_config(&self.rotate_cfg)?;
                        s.set_wallpaper(&cfg)
                    });
                    match result {
                        Ok(()) => {
                            let _ = sender.output("Wallpaper updated".to_string());
                        }
                        Err(e) => {
                            let _ = sender.output(format!("Failed to update wallpaper: {e}"));
                        }
                    }
                }
            }
            WallpaperMsg::SaveSync => {
                match LinomeService::system()
                    .and_then(|s| s.save_wallpaper_sync_config(&self.sync_cfg))
                {
                    Ok(()) => {
                        let state = if self.sync_cfg.enabled {
                            "enabled"
                        } else {
                            "disabled"
                        };
                        let _ = sender.output(format!(
                            "Auto-download settings saved (daily timer {state})"
                        ));
                    }
                    Err(e) => {
                        let _ = sender.output(format!("Failed to save auto-download settings: {e}"));
                    }
                }
            }
            WallpaperMsg::SyncNow => {
                if self.syncing {
                    return;
                }
                let cfg = self.sync_cfg.clone();
                if let Err(e) =
                    LinomeService::system().and_then(|s| s.save_wallpaper_sync_config(&cfg))
                {
                    let _ = sender.output(format!("Failed to save auto-download settings: {e}"));
                    return;
                }
                self.syncing = true;
                sender.spawn_oneshot_command(move || {
                    LinomeService::system()
                        .and_then(|s| s.run_wallpaper_sync())
                        .map_err(|e| e.to_string())
                });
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
        self.syncing = false;
        match message {
            Ok(report) => {
                let _ = sender.output(format!(
                    "Downloaded {} image(s), deleted {} expired file(s)",
                    report.downloaded.len(),
                    report.deleted.len()
                ));
            }
            Err(e) => {
                let _ = sender.output(format!("Download failed: {e}"));
            }
        }
        self.update_view(widgets, sender);
    }
}
