use tempfile::TempDir;

use crate::service::LinomeService;
use crate::test_support::seed_store;

#[test]
fn font_scaling_validation_rejects_out_of_range() {
    let tmp = TempDir::new().unwrap();
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    );

    let mut fonts = svc.get_fonts().unwrap();
    fonts.text_scaling_factor = 0.2;
    assert!(svc.set_fonts(&fonts).is_err());

    fonts.text_scaling_factor = 3.5;
    assert!(svc.set_fonts(&fonts).is_err());

    fonts.text_scaling_factor = 1.25;
    svc.set_fonts(&fonts).unwrap();
    assert_eq!(svc.get_fonts().unwrap().text_scaling_factor, 1.25);
}

#[test]
fn set_individual_fonts_update_only_target_keys() {
    let tmp = TempDir::new().unwrap();
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    );

    let before = svc.get_fonts().unwrap();

    svc.set_interface_font("Inter 11").unwrap();
    let after_iface = svc.get_fonts().unwrap();
    assert_eq!(after_iface.interface_font, "Inter 11");
    assert_eq!(after_iface.document_font, before.document_font);
    assert_eq!(after_iface.monospace_font, before.monospace_font);
    assert_eq!(after_iface.text_scaling_factor, before.text_scaling_factor);

    svc.set_document_font("Lora 12").unwrap();
    let after_doc = svc.get_fonts().unwrap();
    assert_eq!(after_doc.interface_font, "Inter 11");
    assert_eq!(after_doc.document_font, "Lora 12");
    assert_eq!(after_doc.monospace_font, before.monospace_font);
    assert_eq!(after_doc.text_scaling_factor, before.text_scaling_factor);

    svc.set_monospace_font("JetBrains Mono 10").unwrap();
    let after_mono = svc.get_fonts().unwrap();
    assert_eq!(after_mono.interface_font, "Inter 11");
    assert_eq!(after_mono.document_font, "Lora 12");
    assert_eq!(after_mono.monospace_font, "JetBrains Mono 10");
    assert_eq!(after_mono.text_scaling_factor, before.text_scaling_factor);

    assert!(svc.set_text_scaling_factor(0.2).is_err());
    assert!(svc.set_text_scaling_factor(3.5).is_err());
    assert_eq!(
        svc.get_fonts().unwrap().text_scaling_factor,
        before.text_scaling_factor
    );

    svc.set_text_scaling_factor(1.15).unwrap();
    let after_scale = svc.get_fonts().unwrap();
    assert_eq!(after_scale.interface_font, "Inter 11");
    assert_eq!(after_scale.document_font, "Lora 12");
    assert_eq!(after_scale.monospace_font, "JetBrains Mono 10");
    assert_eq!(after_scale.text_scaling_factor, 1.15);
}
