use crate::error::YpError;
use crate::format::{Reader, Writer};
use crate::model::Transaction;
use std::io::{BufReader, Read, Write};

/// Читает по одной транзакции из каждой строки текста без заголовка.
///
/// Поля разделяются `;` в порядке: дата, категория, вид операции, сумма.
/// Пробелы по краям полей удаляются; кавычки и экранирование не поддерживаются.
pub struct TextReader<R: Read> {
    r: BufReader<R>,
}
impl<R: Read> TextReader<R> {
    /// Создаёт буферизованный читатель, принимая владение источником.
    pub fn new(r: R) -> TextReader<R> {
        let reader = BufReader::new(r);
        TextReader { r: reader }
    }
}

impl<R: Read> Reader<Transaction> for TextReader<R> {
    fn read_all(&mut self) -> Result<Vec<Transaction>, YpError> {
        let mut transactions: Vec<Transaction> = Vec::with_capacity(4);
        loop {
            let mut transaction = Transaction::default();
            let read = TextUnmarshaller::unmarshal(&mut transaction, &mut self.r)?;
            if read == 0 {
                break;
            }
            transactions.push(transaction);
        }
        Ok(transactions)
    }
}

/// Записывает по одной транзакции на строку с разделителем `;` без заголовка.
///
/// Каждая запись завершается `\n`. Поля не экранируются, поэтому строки
/// не должны содержать `;` и переводы строк.
pub struct TextWriter<W: Write> {
    w: W,
}

impl<W: Write> TextWriter<W> {
    /// Создаёт писатель, принимая владение назначением с его текущей позиции.
    pub fn new(w: W) -> Self {
        Self { w }
    }
}

impl<W: Write> Writer<Transaction> for TextWriter<W> {
    fn write_all(&mut self, value: &[Transaction]) -> Result<usize, YpError> {
        let mut written = 0;
        for transaction in value.iter() {
            written += TextMarshaller::marshal(transaction, &mut self.w)?;
        }
        Ok(written)
    }
}

/// Сериализация одного значения в строку текстового формата.
pub trait TextMarshaller<W: Write> {
    /// Записывает строку с завершающим `\n` и возвращает число записанных байтов.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода; строка может быть записана частично.
    fn marshal(&self, w: &mut W) -> Result<usize, YpError>;
}

/// Десериализация одного значения из строки текстового формата.
pub trait TextUnmarshaller<R: Read> {
    /// Обновляет значение из следующей строки и возвращает число прочитанных байтов.
    ///
    /// Возвращает `0` при конце потока. Пробелы по краям полей удаляются.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку чтения, числа полей или преобразования значения.
    /// При ошибке значение может быть обновлено частично.
    fn unmarshal(&mut self, r: &mut BufReader<R>) -> Result<usize, YpError>;
}

// ==================== ТЕСТЫ ====================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{OpKind, TransactionAmount};

    #[test]
    fn text_read_write() {
        let expected = "2026-04-01;salary;income;120000\n2026-04-02;rent;expense;40000\n";
        let data = vec![
            Transaction {
                date: "2026-04-01".to_string(),
                category: "salary".to_string(),
                kind: OpKind::Income,
                amount: TransactionAmount::new(120000),
            },
            Transaction {
                date: "2026-04-02".to_string(),
                category: "rent".to_string(),
                kind: OpKind::Expense,
                amount: TransactionAmount::new(40000),
            },
        ];

        let mut buf: Vec<u8> = Vec::new();
        let mut w = TextWriter::new(&mut buf);
        w.write_all(&data).unwrap();
        let actual = String::from_utf8(buf).unwrap();

        assert_eq!(actual.trim(), expected.trim());
        let mut buf_reader = TextReader::new(actual.as_bytes());
        let v = buf_reader.read_all().unwrap();
        assert_eq!(data.len(), v.len());
        for (idx, it) in v.iter().enumerate() {
            assert_eq!(data[idx].date, it.date);
            assert_eq!(data[idx].category, it.category);
            assert_eq!(data[idx].kind, it.kind);
            assert_eq!(data[idx].amount, it.amount);
        }
    }
}
