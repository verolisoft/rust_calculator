use eframe::egui;

use crate::models::calculator_state::CalculatorState;

use super::layout::GRID_GAP;
use super::theme;

mod button;
mod button_rows;

use button::add_button;
use button_rows::BUTTON_ROWS;

pub fn show(
    ui: &mut egui::Ui,
    state: &mut CalculatorState,
    button_size: f32,
) {
    let palette = theme::palette(ui.ctx().theme());
    let grid_rect =
        centered_grid_rect(ui.available_rect_before_wrap(), button_size);

    ui.scope_builder(
        egui::UiBuilder::new().max_rect(grid_rect),
        |ui| {
            egui::Grid::new("calculator_buttons")
                .num_columns(4)
                .spacing([GRID_GAP, GRID_GAP])
                .show(ui, |ui| {
                    for row in BUTTON_ROWS {
                        for spec in row {
                            if add_button(ui, spec, button_size, palette).clicked() {
                                state.execute(spec.action);
                            }
                        }
                        ui.end_row();
                    }
                });
        },
    );
}

fn centered_grid_rect(
    parent_rect: egui::Rect,
    button_size: f32,
) -> egui::Rect {
    let grid_width = (button_size * 4.0) + (GRID_GAP * 3.0);
    let grid_height = (button_size * 5.0) + (GRID_GAP * 4.0);
    let grid_min = egui::pos2(
        parent_rect.center().x - (grid_width / 2.0),
        parent_rect.min.y,
    );

    egui::Rect::from_min_size(grid_min, egui::vec2(grid_width, grid_height))
}

#[cfg(test)]
mod tests;
