use crate::format::{Reader, Writer};
use crate::model::{OpKind, Transaction, TransactionAmount};
use std::error::Error;
use std::io::{Read, Write};

// Read binary file with specific format
pub struct BinaryReader<R: Read> {
    r: R,
}
#[allow(unused)]
impl<R: Read> BinaryReader<R> {
    pub fn new(r: R) -> Self {
        Self { r }
    }
    fn read_i32(&mut self) -> Result<i32, Box<dyn Error>> {
        let mut bytes = [0u8; 4];
        self.r.read_exact(&mut bytes)?;
        let v = i32::from_le_bytes(bytes.try_into().map_err(|_| "invalid int32")?);
        Ok(v)
    }
    fn read_i64(&mut self) -> Result<i64, Box<dyn Error>> {
        let mut bytes = [0u8; 8];
        self.r.read_exact(&mut bytes)?;
        let v = i64::from_le_bytes(bytes.try_into().map_err(|_| "invalid int64")?);
        Ok(v)
    }
    fn read_f32(&mut self) -> Result<f32, Box<dyn Error>> {
        let mut bytes = [0u8; 4];
        self.r.read_exact(&mut bytes)?;
        let v = f32::from_le_bytes(bytes.try_into().map_err(|_| "invalid float")?);
        Ok(v)
    }
    fn read_f64(&mut self) -> Result<f64, Box<dyn Error>> {
        let mut bytes = [0u8; 8];
        self.r.read_exact(&mut bytes)?;
        let v = f64::from_le_bytes(bytes.try_into().map_err(|_| "invalid double")?);
        Ok(v)
    }
    fn read_bool(&mut self) -> Result<bool, Box<dyn Error>> {
        let mut bytes = [0u8; 1];
        self.r.read_exact(&mut bytes)?;
        let v = match bytes[0] {
            0 => false,
            1 => true,
            _ => Err("invalid boolean")?,
        };
        Ok(v)
    }
    fn read_string(&mut self) -> Result<String, Box<dyn Error>> {
        let str_size = self.read_i64()?;
        let mut bytes = vec![0u8; str_size as usize];
        self.r.read_exact(&mut bytes)?;
        let s = String::from_utf8(bytes)?;
        Ok(s)
    }
}

impl<R: Read> Reader<Transaction> for BinaryReader<R> {
    fn read_all(&mut self) -> Result<Vec<Transaction>, Box<dyn Error>> {
        let mut bytes = [0u8; 8];
        self.r.read_exact(&mut bytes)?;
        let mut size = i64::from_le_bytes(bytes.try_into().map_err(|_| "invalid int64")?);
        let mut transactions: Vec<Transaction> = Vec::with_capacity(size as usize);
        while size > 0 {
            let mut transaction = Transaction::default();
            transaction.date = self.read_string()?;
            transaction.category = self.read_string()?;
            transaction.kind = OpKind::try_from(self.read_string()?.as_str())?;
            transaction.amount = TransactionAmount::new(self.read_i64()?);
            transactions.push(transaction);
            size -= 1;
        }
        Ok(transactions)
    }
}

pub struct BinaryWriter<W: Write> {
    w: W,
}
#[allow(unused)]
impl<W: Write> BinaryWriter<W> {
    pub fn new(w: W) -> Self {
        Self { w }
    }

    fn write_i32(&mut self, value: i32) -> Result<usize, Box<dyn Error>> {
        let b = value.to_le_bytes();
        Ok(self.w.write(&b)?)
    }
    fn write_i64(&mut self, value: i64) -> Result<usize, Box<dyn Error>> {
        let b = value.to_le_bytes();
        Ok(self.w.write(&b)?)
    }

    fn write_f32(&mut self, value: f32) -> Result<usize, Box<dyn Error>> {
        let b = value.to_le_bytes();
        Ok(self.w.write(&b)?)
    }

    fn write_f64(&mut self, value: f64) -> Result<usize, Box<dyn Error>> {
        let b = value.to_le_bytes();
        Ok(self.w.write(&b)?)
    }

    fn write_bool(&mut self, value: bool) -> Result<usize, Box<dyn Error>> {
        let b: u8 = match value {
            true => 1,
            false => 0,
        };
        let buf = [b];
        Ok(self.w.write(&buf)?)
    }

    fn write_string(&mut self, value: &str) -> Result<usize, Box<dyn Error>> {
        let str_buf = value.as_bytes();
        let str_size_buf = (str_buf.len() as i64).to_le_bytes();
        self.w.write(&str_size_buf)?;
        self.w.write(&str_buf)?;
        Ok(str_buf.len() + str_size_buf.len())
    }
}

impl<W: Write> Writer<Transaction> for BinaryWriter<W> {
    fn write_all(&mut self, value: &[Transaction]) -> Result<usize, Box<dyn Error>> {
        let size = value.len() as i64;
        let b = size.to_le_bytes();
        let mut written = self.w.write(&b)?;
        for transaction in value.iter() {
            let t = transaction.clone();
            written += self.write_string(t.date.as_str())?;
            written += self.write_string(t.category.as_str())?;
            written += self.write_string(t.kind.to_string().as_str())?;
            written += self.write_i64(t.amount.value())?;
        }
        Ok(written)
    }
}

// ==================== ТЕСТЫ ====================
#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::{Debug, Display};

    fn case<T: PartialEq + Debug + Display>(
        name: &str,
        value: T,
        expected_size: usize,
        write: impl FnOnce(&mut BinaryWriter<&mut Vec<u8>>, &T),
        read: impl FnOnce(&mut BinaryReader<&[u8]>) -> T,
    ) {
        print!("Case {}({}): ", name, value);

        let mut buf = Vec::new();

        {
            let mut writer = BinaryWriter::new(&mut buf);
            write(&mut writer, &value);
        }
        print!("wrote bytes: {}; ", buf.len());
        assert_eq!(buf.len(), expected_size);

        let mut reader = BinaryReader::new(buf.as_slice());

        let actual = read(&mut reader);
        println!("read: {};", actual);
        assert_eq!(actual, value);
    }
    #[test]
    fn text_read_write() {
        case(
            "i32",
            5i32,
            4,
            |w, v| {
                w.write_i32(*v).unwrap();
            },
            |r| r.read_i32().unwrap(),
        );

        case(
            "i64",
            50000i64,
            8,
            |w, v| {
                w.write_i64(*v).unwrap();
            },
            |r| r.read_i64().unwrap(),
        );

        case(
            "f32",
            5.2f32,
            4,
            |w, v| {
                w.write_f32(*v).unwrap();
            },
            |r| r.read_f32().unwrap(),
        );
        case(
            "f64",
            145.2f64,
            8,
            |w, v| {
                w.write_f64(*v).unwrap();
            },
            |r| r.read_f64().unwrap(),
        );
        case(
            "bool",
            true,
            1,
            |w, v| {
                w.write_bool(*v).unwrap();
            },
            |r| r.read_bool().unwrap(),
        );
        case(
            "string",
            "hello world".to_string(),
            19,
            |w, v| {
                w.write_string(v).unwrap();
            },
            |r| r.read_string().unwrap(),
        );
    }
}
