
use crate::calculator::operations::{
    self,
    Operation,
};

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

    pub fn input_digit(&mut self, digit: char) {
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

    pub fn input_decimal(&mut self) {
        self.message = None;

        if self.replace_display {
            self.display = "0".to_string();
            self.replace_display = false;
        }

        if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    pub fn percent(&mut self) {
        self.message = None;

        if let Ok(value) = self.display.parse::<f64>() {
            self.display = (value / 100.0).to_string();
        }
    }

    pub fn select_operation(&mut self, operation: Operation) {
        if let Ok(value) = self.display.parse::<f64>() {
            self.stored_value = Some(value);
            self.pending_operation = Some(operation);
            self.replace_display = true;
            self.message = None;
        }
    }

    pub fn calculate(&mut self) {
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

    pub fn clear(&mut self) {
        self.display = "0".to_string();
        self.stored_value = None;
        self.pending_operation = None;
        self.replace_display = false;
        self.message = None;
    }

    pub fn backspace(&mut self) {
        self.message = None;
        self.replace_display = false;

        self.display.pop();

        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_string();
        }
    }

    pub fn toggle_sign(&mut self) {
        if self.display == "0" {
            return;
        }

        if self.display.starts_with('-') {
            self.display.remove(0);
        } else {
            self.display.insert(0, '-');
        }
    }

    pub fn pending_operation(&self) -> Option<Operation> {
        self.pending_operation
    }
}

#[cfg(test)]
mod tests {
    use super::CalculatorState;

    #[test]
    fn percent_divides_the_display_by_one_hundred() {
        let mut state = CalculatorState::default();

        state.input_digit('5');
        state.input_digit('0');
        state.percent();

        assert_eq!(state.display(), "0.5");
    }
}
