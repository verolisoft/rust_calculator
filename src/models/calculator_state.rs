use crate::calculator::action::CalculatorAction;
use crate::calculator::expression::Expression;

mod backspace;
mod editing;
mod expression_actions;

#[derive(Debug)]
pub struct CalculatorState {
    current_input: String,
    expression_text: String,
    expression: Expression,
    replace_display: bool,
    result_ready: bool,
    message: Option<String>,
}

impl Default for CalculatorState {
    fn default() -> Self {
        Self {
            current_input: "0".to_string(),
            expression_text: String::new(),
            expression: Expression::default(),
            replace_display: false,
            result_ready: false,
            message: None,
        }
    }
}

impl CalculatorState {
    pub fn expression(&self) -> &str {
        &self.expression_text
    }

    pub fn result(&self) -> &str {
        &self.current_input
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    pub fn execute(&mut self, action: CalculatorAction) {
        match action {
            CalculatorAction::InputDigit(digit) => self.input_digit(digit),
            CalculatorAction::InputDecimal => self.input_decimal(),
            CalculatorAction::Percent => self.percent(),
            CalculatorAction::SelectOperation(operation) => {
                self.select_operation(operation);
            }
            CalculatorAction::Calculate => self.calculate(),
            CalculatorAction::Clear => self.clear(),
            CalculatorAction::Backspace => self.backspace(),
            CalculatorAction::ToggleSign => self.toggle_sign(),
        }
    }
}

pub(super) fn ends_with_operation(text: &str) -> bool {
    text.chars()
        .next_back()
        .is_some_and(|character| matches!(character, '+' | '−' | '×' | '÷'))
}

#[cfg(test)]
mod tests;
