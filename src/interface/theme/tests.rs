use super::palette;
use eframe::egui;

#[test]
fn light_and_dark_palettes_have_distinct_backgrounds() {
    assert_ne!(
        palette(egui::Theme::Dark).background,
        palette(egui::Theme::Light).background
    );
}

#[test]
fn operation_color_is_shared_by_both_themes() {
    assert_eq!(
        palette(egui::Theme::Dark).operation_button,
        palette(egui::Theme::Light).operation_button
    );
}
