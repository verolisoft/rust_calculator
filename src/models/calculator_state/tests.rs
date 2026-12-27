mod backspace;
mod expression;
mod input;

use super::CalculatorState;

pub(super) fn input_number(state: &mut CalculatorState, number: &str) {
    for digit in number.chars() {
        state.execute(crate::calculator::action::CalculatorAction::InputDigit(digit));
    }
}
