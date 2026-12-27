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
mod tests;
