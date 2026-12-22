use linome_core::{
    PictureOption, RotationOrder, WallhavenCategory, WallhavenMinResolution, WallhavenSorting,
    WallpaperSyncSource,
};

use super::view::{
    mode_from_index, mode_index_from, order_from_index, order_index_from, sync_source_from_index,
    sync_source_index_from, wallhaven_category_from_index, wallhaven_category_index_from,
    wallhaven_min_res_from_index, wallhaven_min_res_index_from, wallhaven_sorting_from_index,
    wallhaven_sorting_index_from,
};

#[test]
fn mode_index_roundtrips_all_options() {
    for &mode in PictureOption::ALL {
        assert_eq!(mode_from_index(mode_index_from(mode)), mode);
    }
    assert_eq!(mode_from_index(99), PictureOption::Zoom);
}

#[test]
fn order_index_roundtrips() {
    assert_eq!(order_from_index(order_index_from(RotationOrder::Random)), RotationOrder::Random);
    assert_eq!(
        order_from_index(order_index_from(RotationOrder::Sequential)),
        RotationOrder::Sequential
    );
    assert_eq!(order_from_index(99), RotationOrder::Random);
}

#[test]
fn sync_source_index_roundtrips() {
    assert_eq!(
        sync_source_from_index(sync_source_index_from(WallpaperSyncSource::Wallhaven)),
        WallpaperSyncSource::Wallhaven
    );
    assert_eq!(
        sync_source_from_index(sync_source_index_from(WallpaperSyncSource::Custom)),
        WallpaperSyncSource::Custom
    );
    assert_eq!(sync_source_from_index(99), WallpaperSyncSource::Wallhaven);
}

#[test]
fn wallhaven_sorting_index_roundtrips() {
    for sorting in [
        WallhavenSorting::Toplist,
        WallhavenSorting::Latest,
        WallhavenSorting::Random,
        WallhavenSorting::Favorites,
    ] {
        assert_eq!(wallhaven_sorting_from_index(wallhaven_sorting_index_from(sorting)), sorting);
    }
    assert_eq!(wallhaven_sorting_from_index(99), WallhavenSorting::Toplist);
}

#[test]
fn wallhaven_category_index_roundtrips() {
    for category in [
        WallhavenCategory::General,
        WallhavenCategory::Anime,
        WallhavenCategory::People,
        WallhavenCategory::All,
    ] {
        assert_eq!(
            wallhaven_category_from_index(wallhaven_category_index_from(category)),
            category
        );
    }
    assert_eq!(wallhaven_category_from_index(99), WallhavenCategory::General);
}

#[test]
fn wallhaven_min_res_index_roundtrips() {
    for res in [
        WallhavenMinResolution::Any,
        WallhavenMinResolution::Fhd1080p,
        WallhavenMinResolution::Qhd1440p,
        WallhavenMinResolution::Uhd4k,
    ] {
        assert_eq!(wallhaven_min_res_from_index(wallhaven_min_res_index_from(res)), res);
    }
    assert_eq!(wallhaven_min_res_from_index(99), WallhavenMinResolution::Fhd1080p);
}
