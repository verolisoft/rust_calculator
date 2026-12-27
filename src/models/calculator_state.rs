
use crate::calculator::action::CalculatorAction;
use crate::calculator::expression::Expression;
use crate::calculator::operations::Operation;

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

    fn input_digit(&mut self, digit: char) {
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

    fn input_decimal(&mut self) {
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

    fn percent(&mut self) {
        self.message = None;

        if let Ok(value) = self.current_input.parse::<f64>() {
            self.current_input = (value / 100.0).to_string();
        }
    }

    fn select_operation(&mut self, operation: Operation) {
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
                && self.expression_text.ends_with_operation()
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

    fn calculate(&mut self) {
        if self.expression.is_empty() {
            return;
        }

        let Ok(b) = self.current_input.parse::<f64>() else {
            self.message = Some("Numero invalido".to_string());
            return;
        };

        self.expression_text.push_str(&self.current_input);
        self.expression.push_number(b);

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

    fn clear(&mut self) {
        self.current_input = "0".to_string();
        self.expression_text.clear();
        self.expression.clear();
        self.replace_display = false;
        self.result_ready = false;
        self.message = None;
    }

    fn backspace(&mut self) {
        self.message = None;

        if self.replace_display
            && self.expression_text.ends_with_operation()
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

    fn toggle_sign(&mut self) {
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

trait ExpressionText {
    fn ends_with_operation(&self) -> bool;
}

impl ExpressionText for String {
    fn ends_with_operation(&self) -> bool {
        self.chars()
            .next_back()
            .is_some_and(|character| matches!(character, '+' | '−' | '×' | '÷'))
    }
}

#[cfg(test)]
mod tests {
    use crate::calculator::action::CalculatorAction;
    use crate::calculator::operations::Operation;

    use super::CalculatorState;

    #[test]
    fn percent_divides_the_display_by_one_hundred() {
        let mut state = CalculatorState::default();

        state.execute(CalculatorAction::InputDigit('5'));
        state.execute(CalculatorAction::InputDigit('0'));
        state.execute(CalculatorAction::Percent);

        assert_eq!(state.result(), "0.5");
    }

    #[test]
    fn calculates_a_multi_operation_expression_with_precedence() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Add));
        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Add));
        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Multiply));
        input_number(&mut state, "5");
        state.execute(CalculatorAction::SelectOperation(Operation::Subtract));
        input_number(&mut state, "3");
        assert_eq!(visible_display(&state), "15+15+15×5−3");

        state.execute(CalculatorAction::Calculate);

        assert_eq!(state.expression(), "15+15+15×5−3");
        assert_eq!(state.result(), "102");
    }

    #[test]
    fn displays_the_expression_while_it_is_being_entered() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Add));
        assert_eq!(state.expression(), "15+");
        assert_eq!(state.result(), "0");

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Multiply));

        assert_eq!(state.expression(), "15+15×");
        assert_eq!(state.result(), "0");
    }

    #[test]
    fn keeps_the_expression_above_the_result_after_equals() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Add));
        input_number(&mut state, "15");
        state.execute(CalculatorAction::Calculate);

        assert_eq!(state.expression(), "15+15");
        assert_eq!(state.result(), "30");
    }

    #[test]
    fn new_input_after_equals_starts_a_fresh_expression() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Add));
        input_number(&mut state, "15");
        state.execute(CalculatorAction::Calculate);
        state.execute(CalculatorAction::InputDigit('7'));

        assert_eq!(state.expression(), "");
        assert_eq!(state.result(), "7");
    }

    #[test]
    fn replacing_an_operation_updates_the_display() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Add));
        state.execute(CalculatorAction::SelectOperation(Operation::Multiply));

        assert_eq!(state.expression(), "15×");
        assert_eq!(state.result(), "0");
    }

    #[test]
    fn backspace_removes_one_digit_and_keeps_the_expression() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Add));
        input_number(&mut state, "15");
        state.execute(CalculatorAction::Backspace);

        assert_eq!(visible_display(&state), "15+1");
    }

    #[test]
    fn backspace_removes_a_pending_operation() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Subtract));
        state.execute(CalculatorAction::Backspace);

        assert_eq!(state.expression(), "15");
        assert_eq!(state.result(), "0");
    }

    #[test]
    fn a_new_operation_can_follow_a_removed_operation() {
        let mut state = CalculatorState::default();

        input_number(&mut state, "15");
        state.execute(CalculatorAction::SelectOperation(Operation::Subtract));
        state.execute(CalculatorAction::Backspace);
        state.execute(CalculatorAction::SelectOperation(Operation::Multiply));

        assert_eq!(state.expression(), "15×");
        assert_eq!(state.result(), "0");
    }

    fn input_number(state: &mut CalculatorState, number: &str) {
        for digit in number.chars() {
            state.execute(CalculatorAction::InputDigit(digit));
        }
    }

    fn visible_display(state: &CalculatorState) -> String {
        format!("{}{}", state.expression(), state.result())
    }
}
