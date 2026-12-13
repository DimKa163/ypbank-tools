use std::fmt::{Display, Formatter};

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq)]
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
            OpKind::None => write!(f, "none"),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransactionAmount(i64);

impl TransactionAmount {
    pub fn new(value: i64) -> Self {
        TransactionAmount(value)
    }
    pub fn value(&self) -> i64 {
        self.0
    }
}

impl Display for TransactionAmount {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    pub date: String,
    pub category: String,
    pub kind: OpKind,
    pub amount: TransactionAmount,
}

impl Transaction {
    pub fn default() -> Self {
        Self {
            date: "0000-00-00".to_string(),
            category: "".to_string(),
            kind: OpKind::None,
            amount: TransactionAmount::new(0),
        }
    }
}

impl Display for Transaction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "{};{};{};{}",
            self.date, self.category, self.kind, self.amount
        )
    }
}
