use eframe::egui;

use crate::calculator::operations::Operation;
use crate::models::calculator_state::CalculatorState;

const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(31, 31, 31);
const BUTTON_GRAY: egui::Color32 = egui::Color32::from_rgb(158, 158, 158);
const BUTTON_ORANGE: egui::Color32 = egui::Color32::from_rgb(255, 149, 0);
const BUTTON_SIZE: [f32; 2] = [58.0, 58.0];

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

                ui.add_space(68.0);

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
                        .spacing([8.0, 8.0])
                        .show(ui, |ui| {
                            if add_button(ui, "⌫", BUTTON_GRAY).clicked() {
                                self.state.backspace();
                            }
                            if add_button(ui, "AC", BUTTON_GRAY).clicked() {
                                self.state.clear();
                            }
                            if add_button(ui, "%", BUTTON_GRAY).clicked() {
                                self.state.percent();
                            }
                            if add_button(ui, Operation::Divide.symbol(), BUTTON_ORANGE).clicked() {
                                self.state.select_operation(Operation::Divide);
                            }
                            ui.end_row();

                            if add_button(ui, "7", BUTTON_GRAY).clicked() {
                                self.state.input_digit('7');
                            }
                            if add_button(ui, "8", BUTTON_GRAY).clicked() {
                                self.state.input_digit('8');
                            }
                            if add_button(ui, "9", BUTTON_GRAY).clicked() {
                                self.state.input_digit('9');
                            }
                            if add_button(ui, Operation::Multiply.symbol(), BUTTON_ORANGE)
                                .clicked()
                            {
                                self.state.select_operation(Operation::Multiply);
                            }
                            ui.end_row();

                            if add_button(ui, "4", BUTTON_GRAY).clicked() {
                                self.state.input_digit('4');
                            }
                            if add_button(ui, "5", BUTTON_GRAY).clicked() {
                                self.state.input_digit('5');
                            }
                            if add_button(ui, "6", BUTTON_GRAY).clicked() {
                                self.state.input_digit('6');
                            }
                            if add_button(ui, Operation::Subtract.symbol(), BUTTON_ORANGE)
                                .clicked()
                            {
                                self.state.select_operation(Operation::Subtract);
                            }
                            ui.end_row();

                            if add_button(ui, "1", BUTTON_GRAY).clicked() {
                                self.state.input_digit('1');
                            }
                            if add_button(ui, "2", BUTTON_GRAY).clicked() {
                                self.state.input_digit('2');
                            }
                            if add_button(ui, "3", BUTTON_GRAY).clicked() {
                                self.state.input_digit('3');
                            }
                            if add_button(ui, Operation::Add.symbol(), BUTTON_ORANGE).clicked() {
                                self.state.select_operation(Operation::Add);
                            }
                            ui.end_row();

                            if add_button(ui, "±", BUTTON_GRAY).clicked() {
                                self.state.toggle_sign();
                            }
                            if add_button(ui, "0", BUTTON_GRAY).clicked() {
                                self.state.input_digit('0');
                            }
                            if add_button(ui, ".", BUTTON_GRAY).clicked() {
                                self.state.input_decimal();
                            }
                            if add_button(ui, "=", BUTTON_ORANGE).clicked() {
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
) -> egui::Response {
    ui.add_sized(
        BUTTON_SIZE,
        egui::Button::new(
            egui::RichText::new(text)
                .size(24.0)
                .color(egui::Color32::WHITE),
        )
        .fill(fill)
        .corner_radius(egui::CornerRadius::same(29)),
    )
}
