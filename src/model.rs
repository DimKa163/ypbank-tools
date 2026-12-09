use std::fmt::{Display, Formatter};

pub enum Format {
    None = 0,
    Text = 1,
    Csv = 2,
    Binary = 3,
}
#[repr(i32)]
#[derive(Debug, Clone, PartialEq)]
pub enum OpKind {
    None = 0,
    Income = 1,
    Expense = 2,
}

impl TryFrom<&str> for OpKind {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "income" => Ok(OpKind::Income),
            "expense" => Ok(OpKind::Expense),
            _ => Err(format!("Unknown op kind: {}", value)),
        }
    }
}

impl TryFrom<i32> for OpKind {
    type Error = String;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(OpKind::None),
            1 => Ok(OpKind::Income),
            2 => Ok(OpKind::Expense),
            _ => Err(format!("Unknown op kind: {}", value)),
        }
    }
}

impl Display for OpKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            OpKind::Income => write!(f, "income"),
            OpKind::Expense => write!(f, "expense"),
            OpKind::None => write!(f, "none")
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransactionAmount(i64);

impl TransactionAmount {
    pub fn new(value: i64) -> Self {
        TransactionAmount(value)
    }
}

impl Display for TransactionAmount {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Transaction{
    pub date: String,
    pub category: String,
    pub kind: OpKind,
    pub amount: TransactionAmount,
}

impl Display for Transaction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{};{};{};{}", self.date, self.category, self.kind, self.amount)
    }
}