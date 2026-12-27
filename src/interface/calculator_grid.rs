use eframe::egui;

use crate::calculator::action::CalculatorAction;
use crate::calculator::operations::Operation;
use crate::models::calculator_state::CalculatorState;

use super::layout::GRID_GAP;
use super::theme::{self, Palette};

#[derive(Clone, Copy)]
enum ButtonTone {
    Gray,
    Orange,
}

impl ButtonTone {
    fn fill(self, palette: Palette) -> egui::Color32 {
        match self {
            Self::Gray => palette.number_button,
            Self::Orange => palette.operation_button,
        }
    }
}

#[derive(Clone, Copy)]
struct ButtonSpec {
    label: &'static str,
    tone: ButtonTone,
    action: CalculatorAction,
}

impl ButtonSpec {
    const fn new(
        label: &'static str,
        tone: ButtonTone,
        action: CalculatorAction,
    ) -> Self {
        Self {
            label,
            tone,
            action,
        }
    }
}

const BUTTON_ROWS: [[ButtonSpec; 4]; 5] = [
    [
        ButtonSpec::new("⌫", ButtonTone::Gray, CalculatorAction::Backspace),
        ButtonSpec::new("AC", ButtonTone::Gray, CalculatorAction::Clear),
        ButtonSpec::new("%", ButtonTone::Gray, CalculatorAction::Percent),
        ButtonSpec::new(
            "÷",
            ButtonTone::Orange,
            CalculatorAction::SelectOperation(Operation::Divide),
        ),
    ],
    [
        ButtonSpec::new("7", ButtonTone::Gray, CalculatorAction::InputDigit('7')),
        ButtonSpec::new("8", ButtonTone::Gray, CalculatorAction::InputDigit('8')),
        ButtonSpec::new("9", ButtonTone::Gray, CalculatorAction::InputDigit('9')),
        ButtonSpec::new(
            "×",
            ButtonTone::Orange,
            CalculatorAction::SelectOperation(Operation::Multiply),
        ),
    ],
    [
        ButtonSpec::new("4", ButtonTone::Gray, CalculatorAction::InputDigit('4')),
        ButtonSpec::new("5", ButtonTone::Gray, CalculatorAction::InputDigit('5')),
        ButtonSpec::new("6", ButtonTone::Gray, CalculatorAction::InputDigit('6')),
        ButtonSpec::new(
            "−",
            ButtonTone::Orange,
            CalculatorAction::SelectOperation(Operation::Subtract),
        ),
    ],
    [
        ButtonSpec::new("1", ButtonTone::Gray, CalculatorAction::InputDigit('1')),
        ButtonSpec::new("2", ButtonTone::Gray, CalculatorAction::InputDigit('2')),
        ButtonSpec::new("3", ButtonTone::Gray, CalculatorAction::InputDigit('3')),
        ButtonSpec::new(
            "+",
            ButtonTone::Orange,
            CalculatorAction::SelectOperation(Operation::Add),
        ),
    ],
    [
        ButtonSpec::new("±", ButtonTone::Gray, CalculatorAction::ToggleSign),
        ButtonSpec::new("0", ButtonTone::Gray, CalculatorAction::InputDigit('0')),
        ButtonSpec::new(".", ButtonTone::Gray, CalculatorAction::InputDecimal),
        ButtonSpec::new("=", ButtonTone::Orange, CalculatorAction::Calculate),
    ],
];

pub fn show(
    ui: &mut egui::Ui,
    state: &mut CalculatorState,
    button_size: f32,
) {
    let palette = theme::palette(ui.ctx().theme());
    let parent_rect = ui.available_rect_before_wrap();
    let grid_rect = centered_grid_rect(parent_rect, button_size);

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

fn add_button(
    ui: &mut egui::Ui,
    spec: ButtonSpec,
    size: f32,
    palette: Palette,
) -> egui::Response {
    ui.add_sized(
        egui::Vec2::splat(size),
        egui::Button::new(
            egui::RichText::new(spec.label)
                .size(size * 0.414)
                .color(palette.text),
        )
        .fill(spec.tone.fill(palette))
        .corner_radius(egui::CornerRadius::same(
            (size / 2.0).round().min(u8::MAX as f32) as u8,
        )),
    )
}

#[cfg(test)]
mod tests {
    use super::centered_grid_rect;
    use eframe::egui;

    #[test]
    fn grid_rect_is_horizontally_centered_in_its_parent() {
        let parent = egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(715.0, 500.0),
        );

        let grid = centered_grid_rect(parent, 58.0);

        assert_eq!(grid.center().x, parent.center().x);
    }
}

