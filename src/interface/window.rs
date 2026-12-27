use eframe::egui;

use crate::models::calculator_state::CalculatorState;

use super::{calculator_grid, layout, theme};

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
        theme::apply(ui);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BACKGROUND))
            .show(ui, |ui| {
                let available = ui.available_size();
                let button_size =
                    layout::responsive_button_size(available);

                ui.add_space(24.0);

                ui.horizontal(|ui| {
                    ui.add_sized(
                        [150.0, 30.0],
                        egui::Button::new("Mostrar barra lateral")
                            .fill(theme::TOP_BAR_BUTTON)
                            .corner_radius(egui::CornerRadius::same(15)),
                    );

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.add_sized(
                                [34.0, 34.0],
                                egui::Button::new("▦")
                                    .fill(theme::GRID_BUTTON)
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

                calculator_grid::show(ui, &mut self.state, available, button_size);
            });
    }
}
