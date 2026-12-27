use crate::calculator::action::CalculatorAction;

use super::{CalculatorState, input_number};

#[test]
fn percent_divides_the_display_by_one_hundred() {
    let mut state = CalculatorState::default();

    input_number(&mut state, "50");
    state.execute(CalculatorAction::Percent);

    assert_eq!(state.result(), "0.5");
}
