use super::Expression;
use crate::calculator::operations::Operation;

#[test]
fn evaluates_multiplication_before_addition() {
    let mut expression = Expression::default();

    expression.push_number(15.0);
    expression.push_operation(Operation::Add);
    expression.push_number(15.0);
    expression.push_operation(Operation::Add);
    expression.push_number(15.0);
    expression.push_operation(Operation::Multiply);
    expression.push_number(5.0);
    expression.push_operation(Operation::Subtract);
    expression.push_number(3.0);

    assert_eq!(expression.evaluate(), Ok(102.0));
}

#[test]
fn reports_division_by_zero() {
    let mut expression = Expression::default();

    expression.push_number(10.0);
    expression.push_operation(Operation::Divide);
    expression.push_number(0.0);

    assert_eq!(
        expression.evaluate(),
        Err("No se puede dividir entre cero".to_string())
    );
}
