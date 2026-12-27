use crate::calculator::action::CalculatorAction;
use crate::calculator::operations::Operation;

use super::{CalculatorState, input_number};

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
fn replacing_an_operation_updates_the_display() {
    let mut state = CalculatorState::default();

    input_number(&mut state, "15");
    state.execute(CalculatorAction::SelectOperation(Operation::Add));
    state.execute(CalculatorAction::SelectOperation(Operation::Multiply));

    assert_eq!(state.expression(), "15×");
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

fn visible_display(state: &CalculatorState) -> String {
    format!("{}{}", state.expression(), state.result())
}
