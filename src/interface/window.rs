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
        let palette = theme::palette(ui.ctx().theme());

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette.background))
            .show(ui, |ui| {
                ui.add_space(24.0);

                let display_size =
                    layout::responsive_display_size(ui.available_width());
                let expression_size = display_size * 0.55;

                ui.allocate_ui_with_layout(
                    egui::Vec2::new(
                        ui.available_width(),
                        display_size + expression_size + 8.0,
                    ),
                    egui::Layout::top_down(egui::Align::RIGHT),
                    |ui| {
                        ui.label(
                            egui::RichText::new(self.state.expression())
                                .size(expression_size)
                                .color(palette.secondary_text),
                        );
                        ui.label(
                            egui::RichText::new(self.state.result())
                                .size(display_size)
                                .strong(),
                        );
                    },
                );

                if let Some(message) = self.state.message() {
                    ui.colored_label(egui::Color32::LIGHT_RED, message);
                }

                let available = ui.available_size();
                let button_size = layout::responsive_button_size(available);
                calculator_grid::show(ui, &mut self.state, button_size);
            });
    }
}
