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
mod tests;
