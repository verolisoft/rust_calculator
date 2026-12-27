use super::{CalculatorState, ends_with_operation};
use crate::calculator::operations::Operation;

impl CalculatorState {
    pub(super) fn select_operation(&mut self, operation: Operation) {
        if let Ok(value) = self.current_input.parse::<f64>() {
            if self.result_ready {
                self.expression.clear();
                self.expression_text.clear();
                self.result_ready = false;
            }

            if !self.replace_display || self.expression.is_empty() {
                self.expression.push_number(value);
                self.expression_text.push_str(&self.current_input);
            }

            if self.replace_display
                && ends_with_operation(&self.expression_text)
            {
                self.expression_text.pop();
            }

            self.expression.push_operation(operation);
            self.expression_text.push_str(operation.symbol());
            self.current_input = "0".to_string();
            self.replace_display = true;
            self.message = None;
        }
    }

    pub(super) fn calculate(&mut self) {
        if self.expression.is_empty() {
            return;
        }

        let Ok(value) = self.current_input.parse::<f64>() else {
            self.message = Some("Numero invalido".to_string());
            return;
        };

        self.expression_text.push_str(&self.current_input);
        self.expression.push_number(value);

        match self.expression.evaluate() {
            Ok(result) => {
                self.current_input = result.to_string();
                self.expression.clear();
                self.replace_display = true;
                self.result_ready = true;
                self.message = None;
            }
            Err(error) => {
                self.message = Some(error);
                self.expression.clear();
            }
        }
    }
}
