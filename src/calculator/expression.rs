use super::operations::{self, Operation};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Term {
    Number(f64),
    Operation(Operation),
}

#[derive(Debug, Default)]
pub struct Expression {
    terms: Vec<Term>,
}

impl Expression {
    pub fn push_number(&mut self, number: f64) {
        self.terms.push(Term::Number(number));
    }

    pub fn push_operation(&mut self, operation: Operation) {
        if matches!(self.terms.last(), Some(Term::Operation(_))) {
            self.terms.pop();
        }

        self.terms.push(Term::Operation(operation));
    }

    pub fn evaluate(&self) -> Result<f64, String> {
        let mut terms = self.terms.clone();

        apply_precedence(&mut terms, |operation| {
            matches!(operation, Operation::Multiply | Operation::Divide)
        })?;
        apply_precedence(&mut terms, |operation| {
            matches!(operation, Operation::Add | Operation::Subtract)
        })?;

        match terms.as_slice() {
            [Term::Number(result)] => Ok(*result),
            _ => Err("Expresion invalida".to_string()),
        }
    }

    pub fn clear(&mut self) {
        self.terms.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    pub fn pop_operation(&mut self) -> bool {
        if matches!(self.terms.last(), Some(Term::Operation(_))) {
            self.terms.pop();
            true
        } else {
            false
        }
    }

}

fn apply_precedence(
    terms: &mut Vec<Term>,
    should_apply: impl Fn(Operation) -> bool,
) -> Result<(), String> {
    let mut index = 1;

    while index < terms.len() {
        let Term::Operation(operation) = terms[index] else {
            return Err("Expresion invalida".to_string());
        };

        if should_apply(operation) {
            let Some(Term::Number(left)) = terms.get(index - 1).copied() else {
                return Err("Expresion invalida".to_string());
            };
            let Some(Term::Number(right)) = terms.get(index + 1).copied() else {
                return Err("Expresion invalida".to_string());
            };

            let result = operations::calculate(left, right, operation)?;
            terms.splice(index - 1..=index + 1, [Term::Number(result)]);
        } else {
            index += 2;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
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
}
