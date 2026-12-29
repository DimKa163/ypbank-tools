use crate::error::YpError;
use crate::model::Transaction;

pub fn compare_internal(a: &[Transaction], b: &[Transaction]) -> Result<(), YpError> {
    if a.len() != b.len() {
        return Err(YpError::TransactionCountMismatch);
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return Err(YpError::TransactionMismatch {
                pos: i,
                t_a: a[i].clone(),
                t_b: b[i].clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::model::{OpKind, TransactionAmount};

    #[test]
    pub fn test_equal_transactions() {
        let a = vec![
            Transaction {
                date: "2026-12-15".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(250),
            },
            Transaction {
                date: "2026-12-16".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Income,
                amount: TransactionAmount::new(500),
            },
            Transaction {
                date: "2026-12-17".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(125),
            },
        ];
        let b = vec![
            Transaction {
                date: "2026-12-15".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(250),
            },
            Transaction {
                date: "2026-12-16".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Income,
                amount: TransactionAmount::new(500),
            },
            Transaction {
                date: "2026-12-17".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(125),
            },
        ];

        let r = compare_internal(&a, &b);

        assert!(r.is_ok());
    }

    #[test]
    pub fn test_count_mismatch() {
        let a = vec![
            Transaction {
                date: "2026-12-15".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(250),
            },
            Transaction {
                date: "2026-12-16".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Income,
                amount: TransactionAmount::new(500),
            },
            Transaction {
                date: "2026-12-17".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(125),
            },
        ];
        let b = vec![
            Transaction {
                date: "2026-12-15".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(250),
            },
            Transaction {
                date: "2026-12-16".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Income,
                amount: TransactionAmount::new(500),
            },
        ];

        let r = compare_internal(&a, &b);

        assert!(matches!(r, Err(YpError::TransactionCountMismatch)));
    }

    #[test]
    pub fn test_pos_transaction_mismatch() {
        let a = vec![
            Transaction {
                date: "2026-12-15".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(250),
            },
            Transaction {
                date: "2026-12-16".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Income,
                amount: TransactionAmount::new(500),
            },
            Transaction {
                date: "2026-12-17".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(122),
            },
        ];
        let b = vec![
            Transaction {
                date: "2026-12-15".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(250),
            },
            Transaction {
                date: "2026-12-16".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Income,
                amount: TransactionAmount::new(500),
            },
            Transaction {
                date: "2026-12-17".to_string(),
                category: "fff".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(125),
            },
        ];

        let r = compare_internal(&a, &b);
        assert!(matches!(
            r,
            Err(YpError::TransactionMismatch {
                pos: 2,
                t_a: _a,
                t_b: _b
            })
        ));
    }
}
