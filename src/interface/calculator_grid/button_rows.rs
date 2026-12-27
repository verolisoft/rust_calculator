use crate::calculator::action::CalculatorAction;
use crate::calculator::operations::Operation;

use super::button::{ButtonSpec, ButtonTone};

pub(super) const BUTTON_ROWS: [[ButtonSpec; 4]; 5] = [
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
