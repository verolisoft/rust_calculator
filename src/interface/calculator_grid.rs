use eframe::egui;

use crate::calculator::action::CalculatorAction;
use crate::calculator::operations::Operation;
use crate::models::calculator_state::CalculatorState;

use super::layout::GRID_GAP;
use super::theme::{BUTTON_GRAY, BUTTON_ORANGE};

#[derive(Clone, Copy)]
enum ButtonTone {
    Gray,
    Orange,
}

impl ButtonTone {
    fn fill(self) -> egui::Color32 {
        match self {
            Self::Gray => BUTTON_GRAY,
            Self::Orange => BUTTON_ORANGE,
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
    available: egui::Vec2,
    button_size: f32,
) {
    ui.allocate_ui_with_layout(
        available,
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            egui::Grid::new("calculator_buttons")
                .num_columns(4)
                .spacing([GRID_GAP, GRID_GAP])
                .show(ui, |ui| {
                    for row in BUTTON_ROWS {
                        for spec in row {
                            if add_button(ui, spec, button_size).clicked() {
                                state.execute(spec.action);
                            }
                        }
                        ui.end_row();
                    }
                });
        },
    );
}

fn add_button(
    ui: &mut egui::Ui,
    spec: ButtonSpec,
    size: f32,
) -> egui::Response {
    ui.add_sized(
        egui::Vec2::splat(size),
        egui::Button::new(
            egui::RichText::new(spec.label)
                .size(24.0)
                .color(egui::Color32::WHITE),
        )
        .fill(spec.tone.fill())
        .corner_radius(egui::CornerRadius::same(29)),
    )
}

