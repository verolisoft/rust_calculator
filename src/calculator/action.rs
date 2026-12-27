use super::operations::Operation;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CalculatorAction {
    InputDigit(char),
    InputDecimal,
    Percent,
    SelectOperation(Operation),
    Calculate,
    Clear,
    Backspace,
    ToggleSign,
}
