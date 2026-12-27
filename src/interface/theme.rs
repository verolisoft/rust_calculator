use eframe::egui;

pub const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(31, 31, 31);
pub const BUTTON_GRAY: egui::Color32 = egui::Color32::from_rgb(158, 158, 158);
pub const BUTTON_ORANGE: egui::Color32 = egui::Color32::from_rgb(255, 149, 0);
pub const TOP_BAR_BUTTON: egui::Color32 = egui::Color32::from_rgb(48, 48, 48);
pub const GRID_BUTTON: egui::Color32 = egui::Color32::from_rgb(70, 70, 70);

pub fn apply(ui: &mut egui::Ui) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = BACKGROUND;
    visuals.override_text_color = Some(egui::Color32::WHITE);
    ui.ctx().set_visuals(visuals);
}
