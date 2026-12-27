use eframe::egui;

use crate::calculator::operations::Operation;
use crate::models::calculator_state::CalculatorState;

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
        egui::CentralPanel::default().show(ui, |ui| {

            ui.vertical_centered(|ui| {
                ui.heading("Rust Calculator");

                ui.label("Desktop application");

                ui.add_space(20.0);
            });

            // Display

            egui::Frame::group(ui.style())
                .show(ui, |ui| {
                    ui.set_min_height(75.0);

                    ui.with_layout(
                        egui::Layout::right_to_left(
                            egui::Align::Center
                        ),
                        |ui| {
                            ui.label(
                                egui::RichText::new(
                                    self.state.display()
                                )
                                .size(36.0)
                                .strong()
                            );
                        },
                    );
                });

            // Error message

            if let Some(message) = self.state.message() {
                ui.colored_label(
                    egui::Color32::LIGHT_RED,
                    message,
                );
            }

            ui.add_space(15.0);

            // Calculator buttons

            egui::Grid::new("calculator_buttons")
                .num_columns(4)
                .spacing([8.0, 8.0])
                .show(ui, |ui| {

                    let button_size = [65.0, 50.0];

                    // Row 1

                    if ui.add_sized(button_size, egui::Button::new("C")).clicked() {
                        self.state.clear();
                    }

                    if ui.add_sized(button_size, egui::Button::new("⌫")).clicked() {
                        self.state.backspace();
                    }

                    if ui.add_sized(button_size, egui::Button::new("±")).clicked() {
                        self.state.toggle_sign();
                    }

                    if ui.add_sized(button_size, egui::Button::new("÷")).clicked() {
                        self.state.select_operation(Operation::Divide);
                    }

                    ui.end_row();

                    // Row 2

                    if ui.add_sized(button_size, egui::Button::new("7")).clicked() {
                        self.state.input_digit('7');
                    }

                    if ui.add_sized(button_size, egui::Button::new("8")).clicked() {
                        self.state.input_digit('8');
                    }

                    if ui.add_sized(button_size, egui::Button::new("9")).clicked() {
                        self.state.input_digit('9');
                    }

                    if ui.add_sized(button_size, egui::Button::new("×")).clicked() {
                        self.state.select_operation(Operation::Multiply);
                    }

                    ui.end_row();

                    // Row 3

                    if ui.add_sized(button_size, egui::Button::new("4")).clicked() {
                        self.state.input_digit('4');
                    }

                    if ui.add_sized(button_size, egui::Button::new("5")).clicked() {
                        self.state.input_digit('5');
                    }

                    if ui.add_sized(button_size, egui::Button::new("6")).clicked() {
                        self.state.input_digit('6');
                    }

                    if ui.add_sized(button_size, egui::Button::new("−")).clicked() {
                        self.state.select_operation(Operation::Subtract);
                    }

                    ui.end_row();

                    // Row 4

                    if ui.add_sized(button_size, egui::Button::new("1")).clicked() {
                        self.state.input_digit('1');
                    }

                    if ui.add_sized(button_size, egui::Button::new("2")).clicked() {
                        self.state.input_digit('2');
                    }

                    if ui.add_sized(button_size, egui::Button::new("3")).clicked() {
                        self.state.input_digit('3');
                    }

                    if ui.add_sized(button_size, egui::Button::new("+")).clicked() {
                        self.state.select_operation(Operation::Add);
                    }

                    ui.end_row();

                    // Row 5

                    if ui.add_sized(button_size, egui::Button::new("0")).clicked() {
                        self.state.input_digit('0');
                    }

                    if ui.add_sized(button_size, egui::Button::new(".")).clicked() {
                        self.state.input_decimal();
                    }

                    if ui.add_sized(button_size, egui::Button::new("=")).clicked() {
                        self.state.calculate();
                    }

                    ui.end_row();
                });
        });
    }
}
