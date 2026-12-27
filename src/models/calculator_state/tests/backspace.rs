use crate::calculator::action::CalculatorAction;
use crate::calculator::operations::Operation;

use super::{CalculatorState, input_number};

#[test]
fn backspace_removes_one_digit_and_keeps_the_expression() {
    let mut state = CalculatorState::default();

    input_number(&mut state, "15");
    state.execute(CalculatorAction::SelectOperation(Operation::Add));
    input_number(&mut state, "15");
    state.execute(CalculatorAction::Backspace);

    assert_eq!(state.expression(), "15+");
    assert_eq!(state.result(), "1");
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
