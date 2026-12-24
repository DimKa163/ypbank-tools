use crate::error::YpError;
use crate::format::{Reader, Writer};
use crate::model::Transaction;
use std::io::{BufRead, BufReader, Read, Write};

/// Читает транзакции CSV с разделителем `,`.
///
/// Первая строка пропускается как заголовок без проверки содержимого.
/// Далее ожидаются дата, категория, вид операции и сумма. Пробелы по краям
/// полей удаляются; кавычки и экранирование разделителей не поддерживаются.
pub struct CsvReader<R: Read> {
    r: R,
}

impl<R: Read> CsvReader<R> {
    /// Создаёт читатель, принимая владение источником с его текущей позиции.
    pub fn new(r: R) -> Self {
        CsvReader { r }
    }
}

impl<R: Read> Reader<Transaction> for CsvReader<R> {
    fn read_all(&mut self) -> Result<Vec<Transaction>, YpError> {
        let mut buf_reader = BufReader::new(&mut self.r);
        let mut header = String::new();
        buf_reader.read_line(&mut header)?;
        let mut transactions = Vec::with_capacity(4);
        loop {
            let mut transaction = Transaction::default();
            let read = CsvUnmarshaller::unmarshal(&mut transaction, &mut buf_reader)?;
            if read == 0 {
                break;
            }

            transactions.push(transaction);
        }
        Ok(transactions)
    }
}

/// Записывает транзакции CSV с разделителем `,` и переводом строки `\n`.
///
/// Для непустой коллекции сначала записывает `date,category,kind,amount`.
/// Пустая коллекция не записывает даже заголовок. Поля не экранируются,
/// поэтому строки не должны содержать запятые и переводы строк.
pub struct CsvWriter<W: Write> {
    w: W,
}
impl<W: Write> CsvWriter<W> {
    /// Создаёт писатель, принимая владение назначением с его текущей позиции.
    pub fn new(w: W) -> Self {
        CsvWriter { w }
    }
}
impl<W: Write> Writer<Transaction> for CsvWriter<W> {
    fn write_all(&mut self, value: &[Transaction]) -> Result<usize, YpError> {
        let mut written = 0;
        if value.is_empty() {
            return Ok(written);
        }
        let v = Transaction::header();
        let b = v.as_bytes();
        self.w.write_all(b)?;
        written += b.len();
        for transaction in value {
            written += CsvMarshaller::marshal(transaction, &mut self.w)?;
        }
        Ok(written)
    }
}
/// Формирование строки заголовка CSV.
pub trait Header {
    /// Возвращает имена полей в порядке сериализации с завершающим `\n`.
    fn header() -> String;
}

/// Сериализация одного значения в строку CSV без заголовка.
pub trait CsvMarshaller<W: Write> {
    /// Записывает строку с завершающим `\n` и возвращает число записанных байтов.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода; строка может быть записана частично.
    fn marshal(&self, w: &mut W) -> Result<usize, YpError>;
}

/// Десериализация одной строки CSV без чтения заголовка.
pub trait CsvUnmarshaller<R: Read> {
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
    use crate::csv_format::{CsvReader, CsvWriter};
    use crate::format::{Reader, Writer};
    use crate::model::{OpKind, Transaction, TransactionAmount};

    #[test]
    fn csv_read_write() {
        let expected = "date,category,kind,amount\n2026-04-01,salary,income,120000\n2026-04-02,rent,expense,40000\n";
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
        let mut w = CsvWriter::new(&mut buf);
        w.write_all(&data).unwrap();

        let actual = String::from_utf8(buf).unwrap();

        assert_eq!(expected, actual);

        let mut r = CsvReader::new(actual.as_bytes());

        let result = r.read_all().unwrap();

        assert_eq!(result.len(), data.len());
        for (idx, it) in result.iter().enumerate() {
            assert_eq!(data[idx].date, it.date);
            assert_eq!(data[idx].category, it.category);
            assert_eq!(data[idx].kind, it.kind);
            assert_eq!(data[idx].amount, it.amount);
        }
    }
}
