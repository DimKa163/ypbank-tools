use crate::model::TransactionAmount;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum YpError {
    TransactionMismatch {
        pos: i64,
        amount_a: TransactionAmount,
        amount_b: TransactionAmount,
    },
}

impl Display for YpError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            YpError::TransactionMismatch {
                pos,
                amount_a,
                amount_b,
            } => {
                write!(
                    f,
                    "transaction amount mismatch at position {}: amount: {} != {}",
                    pos, amount_a, amount_b
                )
            }
        }
    }
}
