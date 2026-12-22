use super::view::NotificationsView;

#[test]
fn to_config_preserves_banner_and_lock_screen_flags() {
    let view = NotificationsView {
        show_banners: false,
        show_in_lock_screen: true,
    };
    let cfg = view.to_config();
    assert!(!cfg.show_banners);
    assert!(cfg.show_in_lock_screen);
}
