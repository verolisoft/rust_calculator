
use crate::calculator::action::CalculatorAction;
use crate::calculator::operations::{self, Operation};

#[derive(Debug)]
pub struct CalculatorState {
    display: String,
    stored_value: Option<f64>,
    pending_operation: Option<Operation>,
    replace_display: bool,
    message: Option<String>,
}

impl Default for CalculatorState {
    fn default() -> Self {
        Self {
            display: "0".to_string(),
            stored_value: None,
            pending_operation: None,
            replace_display: false,
            message: None,
        }
    }
}

impl CalculatorState {
    pub fn display(&self) -> &str {
        &self.display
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

    fn input_digit(&mut self, digit: char) {
        if !digit.is_ascii_digit() {
            return;
        }

        self.message = None;

        if self.replace_display {
            self.display.clear();
            self.replace_display = false;
        }

        if self.display == "0" {
            self.display.clear();
        }

        self.display.push(digit);
    }

    fn input_decimal(&mut self) {
        self.message = None;

        if self.replace_display {
            self.display = "0".to_string();
            self.replace_display = false;
        }

        if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    fn percent(&mut self) {
        self.message = None;

        if let Ok(value) = self.display.parse::<f64>() {
            self.display = (value / 100.0).to_string();
        }
    }

    fn select_operation(&mut self, operation: Operation) {
        if let Ok(value) = self.display.parse::<f64>() {
            self.stored_value = Some(value);
            self.pending_operation = Some(operation);
            self.replace_display = true;
            self.message = None;
        }
    }

    fn calculate(&mut self) {
        let (Some(a), Some(operation)) = (
            self.stored_value,
            self.pending_operation,
        ) else {
            return;
        };

        let Ok(b) = self.display.parse::<f64>() else {
            self.message = Some("Numero invalido".to_string());
            return;
        };

        match operations::calculate(a, b, operation) {
            Ok(result) => {
                self.display = result.to_string();
                self.stored_value = None;
                self.pending_operation = None;
                self.replace_display = true;
                self.message = None;
            }

            Err(error) => {
                self.message = Some(error);
                self.stored_value = None;
                self.pending_operation = None;
            }
        }
    }

    fn clear(&mut self) {
        self.display = "0".to_string();
        self.stored_value = None;
        self.pending_operation = None;
        self.replace_display = false;
        self.message = None;
    }

    fn backspace(&mut self) {
        self.message = None;
        self.replace_display = false;

        self.display.pop();

        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_string();
        }
    }

    fn toggle_sign(&mut self) {
        if self.display == "0" {
            return;
        }

        if self.display.starts_with('-') {
            self.display.remove(0);
        } else {
            self.display.insert(0, '-');
        }
    }

}

#[cfg(test)]
mod tests {
    use crate::calculator::action::CalculatorAction;

    use super::CalculatorState;

    #[test]
    fn percent_divides_the_display_by_one_hundred() {
        let mut state = CalculatorState::default();

        state.execute(CalculatorAction::InputDigit('5'));
        state.execute(CalculatorAction::InputDigit('0'));
        state.execute(CalculatorAction::Percent);

        assert_eq!(state.display(), "0.5");
    }
}
