use super::CalculatorState;

impl CalculatorState {
    pub(super) fn input_digit(&mut self, digit: char) {
        if !digit.is_ascii_digit() {
            return;
        }

        self.message = None;

        if self.result_ready {
            self.expression_text.clear();
            self.result_ready = false;
        }

        if self.replace_display {
            self.current_input.clear();
            self.replace_display = false;
        }

        if self.current_input == "0" {
            self.current_input.clear();
        }

        self.current_input.push(digit);
    }

    pub(super) fn input_decimal(&mut self) {
        self.message = None;

        if self.result_ready {
            self.expression_text.clear();
            self.result_ready = false;
        }

        if self.replace_display {
            self.current_input = "0".to_string();
            self.replace_display = false;
        }

        if !self.current_input.contains('.') {
            self.current_input.push('.');
        }
    }

    pub(super) fn percent(&mut self) {
        self.message = None;

        if let Ok(value) = self.current_input.parse::<f64>() {
            self.current_input = (value / 100.0).to_string();
        }
    }

    pub(super) fn clear(&mut self) {
        self.current_input = "0".to_string();
        self.expression_text.clear();
        self.expression.clear();
        self.replace_display = false;
        self.result_ready = false;
        self.message = None;
    }

    pub(super) fn toggle_sign(&mut self) {
        if self.current_input == "0" {
            return;
        }

        if self.current_input.starts_with('-') {
            self.current_input.remove(0);
        } else {
            self.current_input.insert(0, '-');
        }
        self.result_ready = false;
    }
}

