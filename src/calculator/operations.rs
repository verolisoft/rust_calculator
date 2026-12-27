
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Operation {
    pub fn symbol(self) -> &'static str {
        match self {
            Operation::Add => "+",
            Operation::Subtract => "−",
            Operation::Multiply => "×",
            Operation::Divide => "÷",
        }
    }
}

/// Ejecuta una operación matemática.
///
/// Devuelve:
/// - Ok(f64): si la operación se realizó correctamente.
/// - Err(String): si ocurrió un error.
pub fn calculate(
    a: f64,
    b: f64,
    operation: Operation,
) -> Result<f64, String> {
    match operation {
        Operation::Add => Ok(a + b),

        Operation::Subtract => Ok(a - b),

        Operation::Multiply => Ok(a * b),

        Operation::Divide => {
            if b == 0.0 {
                Err("No se puede dividir entre cero".to_string())
            } else {
                Ok(a / b)
            }
        }
    }
}
