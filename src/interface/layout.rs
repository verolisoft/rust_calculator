use eframe::egui;

pub const GRID_GAP: f32 = 8.0;
const MAX_BUTTON_SIZE: f32 = 58.0;
const MIN_BUTTON_SIZE: f32 = 44.0;

pub fn responsive_button_size(available: egui::Vec2) -> f32 {
    const HORIZONTAL_MARGIN: f32 = 24.0;
    const TOP_CONTENT_HEIGHT: f32 = 24.0 + 34.0 + 12.0 + 48.0 + 12.0;

    let width_button =
        (available.x - HORIZONTAL_MARGIN - (GRID_GAP * 3.0)) / 4.0;
    let height_button =
        (available.y - TOP_CONTENT_HEIGHT - (GRID_GAP * 4.0)) / 5.0;

    width_button
        .min(height_button)
        .clamp(MIN_BUTTON_SIZE, MAX_BUTTON_SIZE)
}

#[cfg(test)]
mod tests {
    use super::{MAX_BUTTON_SIZE, MIN_BUTTON_SIZE, responsive_button_size};
    use eframe::egui;

    #[test]
    fn uses_the_largest_button_that_fits_the_window() {
        assert_eq!(
            responsive_button_size(egui::Vec2::new(340.0, 480.0)),
            MAX_BUTTON_SIZE
        );
    }

    #[test]
    fn shrinks_buttons_at_the_minimum_window_size() {
        let size = responsive_button_size(egui::Vec2::new(320.0, 440.0));

        assert!(size >= MIN_BUTTON_SIZE);
        assert!(size < MAX_BUTTON_SIZE);
    }
}
