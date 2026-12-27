use eframe::egui;

use crate::calculator::operations::Operation;
use crate::models::calculator_state::CalculatorState;

const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(31, 31, 31);
const BUTTON_GRAY: egui::Color32 = egui::Color32::from_rgb(158, 158, 158);
const BUTTON_ORANGE: egui::Color32 = egui::Color32::from_rgb(255, 149, 0);
const MAX_BUTTON_SIZE: f32 = 58.0;
const MIN_BUTTON_SIZE: f32 = 44.0;
const GRID_GAP: f32 = 8.0;

pub struct CalculatorApp {
    state: CalculatorState,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self {
            state: CalculatorState::default(),
        }
    }
}

impl eframe::App for CalculatorApp {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BACKGROUND;
        visuals.window_fill = BACKGROUND;
        visuals.override_text_color = Some(egui::Color32::WHITE);
        ui.ctx().set_visuals(visuals);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BACKGROUND))
            .show(ui, |ui| {
                let available = ui.available_size();
                let button_size = responsive_button_size(available);

                ui.add_space(24.0);

                ui.horizontal(|ui| {
                    ui.add_sized(
                        [150.0, 30.0],
                        egui::Button::new("Mostrar barra lateral")
                            .fill(egui::Color32::from_rgb(48, 48, 48))
                            .corner_radius(egui::CornerRadius::same(15)),
                    );

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.add_sized(
                                [34.0, 34.0],
                                egui::Button::new("▦")
                                    .fill(egui::Color32::from_rgb(70, 70, 70))
                                    .corner_radius(egui::CornerRadius::same(17)),
                            );
                        },
                    );
                });

                ui.add_space(12.0);

                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width(), 48.0),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new(self.state.display())
                                .size(40.0)
                                .strong(),
                        );
                    },
                );

                if let Some(message) = self.state.message() {
                    ui.colored_label(egui::Color32::LIGHT_RED, message);
                }

                ui.vertical_centered(|ui| {
                    egui::Grid::new("calculator_buttons")
                        .num_columns(4)
                        .spacing([GRID_GAP, GRID_GAP])
                        .show(ui, |ui| {
                            if add_button(ui, "⌫", BUTTON_GRAY, button_size).clicked() {
                                self.state.backspace();
                            }
                            if add_button(ui, "AC", BUTTON_GRAY, button_size).clicked() {
                                self.state.clear();
                            }
                            if add_button(ui, "%", BUTTON_GRAY, button_size).clicked() {
                                self.state.percent();
                            }
                            if add_button(
                                ui,
                                Operation::Divide.symbol(),
                                BUTTON_ORANGE,
                                button_size,
                            )
                            .clicked()
                            {
                                self.state.select_operation(Operation::Divide);
                            }
                            ui.end_row();

                            if add_button(ui, "7", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('7');
                            }
                            if add_button(ui, "8", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('8');
                            }
                            if add_button(ui, "9", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('9');
                            }
                            if add_button(
                                ui,
                                Operation::Multiply.symbol(),
                                BUTTON_ORANGE,
                                button_size,
                            )
                            .clicked()
                            {
                                self.state.select_operation(Operation::Multiply);
                            }
                            ui.end_row();

                            if add_button(ui, "4", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('4');
                            }
                            if add_button(ui, "5", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('5');
                            }
                            if add_button(ui, "6", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('6');
                            }
                            if add_button(
                                ui,
                                Operation::Subtract.symbol(),
                                BUTTON_ORANGE,
                                button_size,
                            )
                            .clicked()
                            {
                                self.state.select_operation(Operation::Subtract);
                            }
                            ui.end_row();

                            if add_button(ui, "1", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('1');
                            }
                            if add_button(ui, "2", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('2');
                            }
                            if add_button(ui, "3", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('3');
                            }
                            if add_button(
                                ui,
                                Operation::Add.symbol(),
                                BUTTON_ORANGE,
                                button_size,
                            )
                            .clicked()
                            {
                                self.state.select_operation(Operation::Add);
                            }
                            ui.end_row();

                            if add_button(ui, "±", BUTTON_GRAY, button_size).clicked() {
                                self.state.toggle_sign();
                            }
                            if add_button(ui, "0", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_digit('0');
                            }
                            if add_button(ui, ".", BUTTON_GRAY, button_size).clicked() {
                                self.state.input_decimal();
                            }
                            if add_button(ui, "=", BUTTON_ORANGE, button_size).clicked() {
                                self.state.calculate();
                            }
                            ui.end_row();
                        });
                });
            });
    }
}

fn add_button(
    ui: &mut egui::Ui,
    text: &str,
    fill: egui::Color32,
    size: f32,
) -> egui::Response {
    ui.add_sized(
        egui::Vec2::splat(size),
        egui::Button::new(
            egui::RichText::new(text)
                .size(24.0)
                .color(egui::Color32::WHITE),
        )
        .fill(fill)
        .corner_radius(egui::CornerRadius::same(29)),
    )
}

fn responsive_button_size(available: egui::Vec2) -> f32 {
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
