use super::{
    MIN_BUTTON_SIZE, MIN_DISPLAY_SIZE, responsive_button_size,
    responsive_display_size,
};
use eframe::egui;

#[test]
fn grows_buttons_with_the_available_window() {
    let small = responsive_button_size(egui::Vec2::new(340.0, 350.0));
    let large = responsive_button_size(egui::Vec2::new(715.0, 550.0));

    assert!(large > small);
}

#[test]
fn shrinks_buttons_at_the_minimum_window_size() {
    let size = responsive_button_size(egui::Vec2::new(320.0, 310.0));

    assert!(size >= MIN_BUTTON_SIZE);
}

#[test]
fn display_grows_with_the_window_width() {
    let small = responsive_display_size(320.0);
    let large = responsive_display_size(715.0);

    assert_eq!(small, MIN_DISPLAY_SIZE);
    assert!(large > small);
}
