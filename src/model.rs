use crate::bin_format::BinMarshaller;
use crate::bin_format::BinUnmarshaller;
use crate::bin_format::BinaryReader;
use crate::bin_format::BinaryWriter;
use crate::csv_format::CsvMarshaller;
use crate::csv_format::CsvUnmarshaller;
use crate::csv_format::Header;
use crate::error::YpError;
use crate::text_format::{TextMarshaller, TextUnmarshaller};
use std::fmt::{Display, Formatter};
use std::io::{BufRead, BufReader, Read, Write};
use ypbank_macros::{
    BinMarshal, BinUnmarshal, CsvHeader, CsvMarshal, CsvUnmarshal, TextMarshal, TextUnmarshal,
};
/// Вид финансовой операции.
///
/// Строковое преобразование принимает только `income` и `expense`.
/// Преобразование из `i32` принимает также `0` для [`OpKind::None`].
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OpKind {
    /// Неопределённая операция; используется в транзакции по умолчанию.
    None = 0,
    /// Поступление средств, строковое представление `income`.
    Income = 1,
    /// Расход средств, строковое представление `expense`.
    Expense = 2,
}

impl TryFrom<&str> for OpKind {
    type Error = YpError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "income" => Ok(OpKind::Income),
            "expense" => Ok(OpKind::Expense),
            _ => Err(YpError::InvalidOperation(value.to_string())),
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
    fn marshal(&self, w: &mut BinaryWriter<W>) -> Result<usize, YpError> {
        w.write_string(&self.to_string().as_str())
    }
}

impl<R: Read> BinUnmarshaller<R> for OpKind {
    fn unmarshal(&mut self, r: &mut BinaryReader<R>) -> Result<usize, YpError> {
        *self = OpKind::try_from(r.read_string()?.as_str())?;
        Ok(0)
    }
}
/// Целочисленная сумма транзакции без заданной валюты и масштаба.
///
/// Допускает весь диапазон `i64`, включая отрицательные значения.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransactionAmount(i64);

impl TransactionAmount {
    /// Создаёт сумму без дополнительной проверки значения.
    pub fn new(value: i64) -> Self {
        TransactionAmount(value)
    }
    /// Возвращает исходное целочисленное значение суммы.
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
    type Error = YpError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.parse::<i64>() {
            Ok(value) => Ok(TransactionAmount::new(value)),
            Err(e) => Err(YpError::ConvertData(e.to_string())),
        }
    }
}

impl<W: Write> BinMarshaller<W> for TransactionAmount {
    fn marshal(&self, w: &mut BinaryWriter<W>) -> Result<usize, YpError> {
        w.write_i64(self.0)
    }
}
impl From<i64> for TransactionAmount {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl<R: Read> BinUnmarshaller<R> for TransactionAmount {
    fn unmarshal(&mut self, r: &mut BinaryReader<R>) -> Result<usize, YpError> {
        let s = r.read_i64()?;
        self.0 = s;
        Ok(s.to_le_bytes().len())
    }
}
/// Финансовая транзакция с поддержкой текстовой, CSV и бинарной сериализации.
///
/// Порядок полей во всех форматах: дата, категория, вид операции, сумма.
/// В текстовом формате используется `;`, в CSV — `,`; экранирование отсутствует.
/// Дата и категория хранятся как строки без проверки формата.
///
/// Значение по умолчанию содержит дату `0000-00-00`, пустую категорию,
/// [`OpKind::None`] и нулевую сумму. Вид `None` выводится как `none`,
/// но не принимается строковым парсером, в том числе при чтении BIN.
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
    /// Дата операции; ожидается `YYYY-MM-DD`, но формат не проверяется.
    #[pos(order = 0)]
    pub date: String,
    /// Категория операции без разделителей формата и переводов строк.
    #[pos(order = 1)]
    pub category: String,
    /// Поступление или расход средств.
    #[pos(order = 2)]
    pub kind: OpKind,
    /// Целочисленная сумма операции.
    #[pos(order = 3)]
    pub amount: TransactionAmount,
}

impl Default for Transaction {
    fn default() -> Self {
        Self {
            date: "0000-00-00".to_string(),
            category: "".to_string(),
            kind: OpKind::None,
            amount: TransactionAmount::new(0),
        }
    }
}

impl Display for Transaction {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(
            f,
            "{};{};{};{}",
            self.date, self.category, self.kind, self.amount
        )
    }
}
