use eframe::egui;

pub const GRID_GAP: f32 = 8.0;
const MIN_BUTTON_SIZE: f32 = 44.0;
const MIN_DISPLAY_SIZE: f32 = 40.0;

pub fn responsive_button_size(available: egui::Vec2) -> f32 {
    const HORIZONTAL_MARGIN: f32 = 24.0;

    let width_button =
        (available.x - HORIZONTAL_MARGIN - (GRID_GAP * 3.0)) / 4.0;
    let height_button =
        (available.y - (GRID_GAP * 4.0)) / 5.0;

    width_button
        .min(height_button)
        .max(MIN_BUTTON_SIZE)
}

pub fn responsive_display_size(available_width: f32) -> f32 {
    (available_width * 0.12).max(MIN_DISPLAY_SIZE)
}

#[cfg(test)]
mod tests {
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
}
