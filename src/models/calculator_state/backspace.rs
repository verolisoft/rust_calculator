use super::{CalculatorState, ends_with_operation};

impl CalculatorState {
    pub(super) fn backspace(&mut self) {
        self.message = None;

        if self.replace_display
            && ends_with_operation(&self.expression_text)
        {
            self.expression.pop_operation();
            self.expression_text.pop();
            self.current_input = "0".to_string();
            return;
        }

        if self.result_ready {
            self.result_ready = false;
        }

        self.replace_display = false;
        self.current_input.pop();

        if self.current_input.is_empty() || self.current_input == "-" {
            self.current_input = "0".to_string();
        }
    }
}
