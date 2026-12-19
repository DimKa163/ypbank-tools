use crate::bin_format::BinMarshaller;
use crate::bin_format::BinUnmarshaller;
use crate::bin_format::BinaryReader;
use crate::bin_format::BinaryWriter;
use crate::csv_format::CsvMarshaller;
use crate::csv_format::CsvUnmarshaller;
use crate::csv_format::Header;
use crate::text_format::{TextMarshaller, TextUnmarshaller};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io::{BufRead, BufReader, Read, Write};
use ypbank_macros::{
    BinMarshal, BinUnmarshal, CsvHeader, CsvMarshal, CsvUnmarshal, TextMarshal, TextUnmarshal,
};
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

impl<W: Write> BinMarshaller<W> for OpKind {
    fn marshal(&self, w: &mut BinaryWriter<W>) -> Result<usize, Box<dyn Error>> {
        w.write_string(&self.to_string().as_str())
    }
}

impl<R: Read> BinUnmarshaller<R> for OpKind {
    fn unmarshal(&mut self, r: &mut BinaryReader<R>) -> Result<usize, Box<dyn Error>> {
        *self = OpKind::try_from(r.read_string()?.as_str())?;
        Ok(0)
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

impl TryFrom<&str> for TransactionAmount {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.parse::<i64>() {
            Ok(value) => Ok(TransactionAmount::new(value)),
            Err(e) => Err(e.to_string()),
        }
    }
}

impl TryFrom<i64> for TransactionAmount {
    type Error = String;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Ok(TransactionAmount::new(value))
    }
}

impl<W: Write> BinMarshaller<W> for TransactionAmount {
    fn marshal(&self, w: &mut BinaryWriter<W>) -> Result<usize, Box<dyn Error>> {
        w.write_i64(self.0)
    }
}

impl<R: Read> BinUnmarshaller<R> for TransactionAmount {
    fn unmarshal(&mut self, r: &mut BinaryReader<R>) -> Result<usize, Box<dyn Error>> {
        let s = r.read_i64()?;
        self.0 = s;
        Ok(s.to_le_bytes().len())
    }
}
#[derive(
    Debug,
    Clone,
    PartialEq,
    TextMarshal,
    TextUnmarshal,
    CsvHeader,
    CsvMarshal,
    CsvUnmarshal,
    BinMarshal,
    BinUnmarshal,
)]
#[text(sep = ";")]
#[csv(sep = ",")]
pub struct Transaction {
    #[pos(order = 0)]
    pub date: String,
    #[pos(order = 1)]
    pub category: String,
    #[pos(order = 2)]
    pub kind: OpKind,
    #[pos(order = 3)]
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
