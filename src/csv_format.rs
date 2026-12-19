use crate::format::{Reader, Writer};
use crate::model::Transaction;
use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};

pub struct CsvReader<R: Read> {
    r: R,
}

impl<R: Read> CsvReader<R> {
    pub fn new(r: R) -> Self {
        CsvReader { r }
    }
}

impl<R: Read> Reader<Transaction> for CsvReader<R> {
    fn read_all(&mut self) -> Result<Vec<Transaction>, Box<dyn Error>> {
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

pub struct CsvWriter<W: Write> {
    w: W,
}
impl<W: Write> CsvWriter<W> {
    pub fn new(w: W) -> Self {
        CsvWriter { w }
    }
}
impl<W: Write> Writer<Transaction> for CsvWriter<W> {
    fn write_all(&mut self, value: &[Transaction]) -> Result<usize, Box<dyn Error>> {
        let mut written = 0;
        let v = value[0].clone().header();
        written += self.w.write(v.as_bytes())?;
        for transaction in value {
            written += CsvMarshaller::marshal(transaction, &mut self.w)?;
        }
        Ok(written)
    }
}
pub trait Header {
    fn header(self) -> String;
}

pub trait CsvMarshaller<W: Write> {
    fn marshal(&self, w: &mut W) -> Result<usize, Box<dyn Error>>;
}

pub trait CsvUnmarshaller<R: Read> {
    fn unmarshal(&mut self, r: &mut BufReader<R>) -> Result<usize, Box<dyn Error>>;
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
