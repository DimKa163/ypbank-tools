use crate::error::YpError;
use crate::format::{Reader, Writer};
use crate::model::Transaction;
use std::io::{Read, Write};

/// Читатель бинарных транзакций и примитивных значений.
///
/// Числа читаются в порядке little-endian. Коллекция начинается с `i64`,
/// задающего количество записей (не более 1 000 000), затем идут поля транзакций:
/// дата и категория как строки UTF-8, вид операции как строка и сумма как `i64`.
/// Каждая строка имеет префикс длины в байтах типа `i64`.
pub struct BinaryReader<R: Read> {
    r: R,
}
const MAX_STRING_SIZE: usize = 1024 * 1024;

const MAX_TRANSACTION_COUNT: usize = 1_000_000;
#[allow(unused)]
impl<R: Read> BinaryReader<R> {
    /// Создаёт читатель, принимая владение источником с его текущей позиции.
    pub fn new(r: R) -> Self {
        Self { r }
    }
    /// Читает четырёхбайтовое целое в порядке little-endian.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода, если не удалось прочитать все четыре байта.
    pub fn read_i32(&mut self) -> Result<i32, YpError> {
        let mut bytes = [0u8; 4];
        self.r.read_exact(&mut bytes)?;
        let v = i32::from_le_bytes(
            bytes
                .try_into()
                .map_err(|_| YpError::ConvertData("invalid i32".to_string()))?,
        );
        Ok(v)
    }
    /// Читает восьмибайтовое целое в порядке little-endian.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода, если не удалось прочитать все восемь байтов.
    pub fn read_i64(&mut self) -> Result<i64, YpError> {
        let mut bytes = [0u8; 8];
        self.r.read_exact(&mut bytes)?;
        let v = i64::from_le_bytes(
            bytes
                .try_into()
                .map_err(|_| YpError::ConvertData("invalid i64".to_string()))?,
        );
        Ok(v)
    }
    /// Читает четырёхбайтовое число с плавающей точкой в порядке little-endian.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода, если не удалось прочитать все четыре байта.
    pub fn read_f32(&mut self) -> Result<f32, YpError> {
        let mut bytes = [0u8; 4];
        self.r.read_exact(&mut bytes)?;
        let v = f32::from_le_bytes(
            bytes
                .try_into()
                .map_err(|_| YpError::ConvertData("invalid f32".to_string()))?,
        );
        Ok(v)
    }
    /// Читает восьмибайтовое число с плавающей точкой в порядке little-endian.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода, если не удалось прочитать все восемь байтов.
    pub fn read_f64(&mut self) -> Result<f64, YpError> {
        let mut bytes = [0u8; 8];
        self.r.read_exact(&mut bytes)?;
        let v = f64::from_le_bytes(
            bytes
                .try_into()
                .map_err(|_| YpError::ConvertData("invalid f64".to_string()))?,
        );
        Ok(v)
    }
    /// Читает один байт: `0` означает `false`, `1` означает `true`.
    ///
    /// # Errors
    ///
    /// Возвращает [`YpError::ConvertData`] для другого значения байта
    /// или ошибку ввода-вывода при чтении.
    pub fn read_bool(&mut self) -> Result<bool, YpError> {
        let mut bytes = [0u8; 1];
        self.r.read_exact(&mut bytes)?;
        let v = match bytes[0] {
            0 => false,
            1 => true,
            _ => Err(YpError::ConvertData("invalid bool".to_string()))?,
        };
        Ok(v)
    }
    /// Читает строку UTF-8 с восьмибайтовым префиксом длины в байтах.
    ///
    /// Префикс — неотрицательное `i64` в порядке little-endian.
    /// Максимальная длина строки составляет 1 МиБ (1 048 576 байтов).
    ///
    /// # Errors
    ///
    /// Возвращает [`YpError::InvalidSchema`] для недопустимой длины,
    /// [`YpError::ConvertData`] для неверного UTF-8 или ошибку ввода-вывода.
    pub fn read_string(&mut self) -> Result<String, YpError> {
        let str_size = usize::try_from(self.read_i64()?)
            .map_err(|_| YpError::InvalidSchema)?;
        if str_size > MAX_STRING_SIZE {
            return Err(YpError::InvalidSchema);
        }
        let mut bytes = vec![0u8; str_size];
        self.r.read_exact(&mut bytes)?;
        let s = String::from_utf8(bytes)?;
        Ok(s)
    }
}

impl<R: Read> Reader<Transaction> for BinaryReader<R> {
    fn read_all(&mut self) -> Result<Vec<Transaction>, YpError> {
        let mut size = usize::try_from(self.read_i64()?)
            .map_err(|_| YpError::InvalidSchema)?;
        if size > MAX_TRANSACTION_COUNT {
            return Err(YpError::InvalidSchema);
        }
        let mut transactions: Vec<Transaction> = Vec::with_capacity(size);
        while size > 0 {
            let mut transaction = Transaction::default();
            BinUnmarshaller::unmarshal(&mut transaction, self)?;
            transactions.push(transaction);
            size -= 1;
        }
        Ok(transactions)
    }
}

/// Писатель бинарных транзакций и примитивных значений в порядке little-endian.
///
/// Формат соответствует [`BinaryReader`]. Запись не проверяет ограничения
/// читателя на длину строк и количество транзакций.
pub struct BinaryWriter<W: Write> {
    w: W,
}
#[allow(unused)]
impl<W: Write> BinaryWriter<W> {
    /// Создаёт писатель, принимая владение назначением с его текущей позиции.
    pub fn new(w: W) -> Self {
        Self { w }
    }

    /// Записывает `i32` в порядке little-endian и возвращает `4`.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода при записи.
    pub fn write_i32(&mut self, value: i32) -> Result<usize, YpError> {
        let b = value.to_le_bytes();
        self.w.write_all(&b)?;
        Ok(b.len())
    }
    /// Записывает `i64` в порядке little-endian и возвращает `8`.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода при записи.
    pub fn write_i64(&mut self, value: i64) -> Result<usize, YpError> {
        let b = value.to_le_bytes();
        self.w.write_all(&b)?;
        Ok(b.len())
    }

    /// Записывает `f32` в порядке little-endian и возвращает `4`.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода при записи.
    pub fn write_f32(&mut self, value: f32) -> Result<usize, YpError> {
        let b = value.to_le_bytes();
        self.w.write_all(&b)?;
        Ok(b.len())
    }

    /// Записывает `f64` в порядке little-endian и возвращает `8`.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода при записи.
    pub fn write_f64(&mut self, value: f64) -> Result<usize, YpError> {
        let b = value.to_le_bytes();
        self.w.write_all(&b)?;
        Ok(b.len())
    }

    /// Записывает `false` как байт `0`, `true` как байт `1` и возвращает `1`.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода при записи.
    pub fn write_bool(&mut self, value: bool) -> Result<usize, YpError> {
        let b: u8 = match value {
            true => 1,
            false => 0,
        };
        let buf = [b];
        self.w.write_all(&buf)?;
        Ok(buf.len())
    }

    /// Записывает длину строки как little-endian `i64`, затем её байты UTF-8.
    ///
    /// Возвращает число байтов строки плюс восемь байтов префикса.
    /// Ограничение читателя в 1 МиБ здесь не проверяется.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку ввода-вывода; часть данных уже может быть записана.
    pub fn write_string(&mut self, value: &str) -> Result<usize, YpError> {
        let str_buf = value.as_bytes();
        let str_size_buf = (str_buf.len() as i64).to_le_bytes();
        self.w.write_all(&str_size_buf)?;
        self.w.write_all(&str_buf)?;
        Ok(str_buf.len() + str_size_buf.len())
    }
}

impl<W: Write> Writer<Transaction> for BinaryWriter<W> {
    fn write_all(&mut self, value: &[Transaction]) -> Result<usize, YpError> {
        let mut written = self.write_i64(value.len() as i64)?;

        for transaction in value {
            written += BinMarshaller::marshal(transaction, self)?;
        }

        Ok(written)
    }
}

/// Сериализация одного значения в бинарный формат.
pub trait BinMarshaller<W: Write> {
    /// Записывает значение и возвращает число записанных байтов.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку сериализации или ввода-вывода.
    fn marshal(&self, w: &mut BinaryWriter<W>) -> Result<usize, YpError>;
}

/// Десериализация одного значения из бинарного формата.
pub trait BinUnmarshaller<R: Read> {
    /// Обновляет значение данными из читателя и возвращает счётчик реализации.
    ///
    /// Счётчик не всегда отражает число прочитанных байтов: derive-реализация
    /// для транзакции и реализация для вида операции возвращают `0`.
    ///
    /// # Errors
    ///
    /// Возвращает ошибку чтения, схемы или преобразования. Значение может быть
    /// частично обновлено до возникновения ошибки.
    fn unmarshal(&mut self, r: &mut BinaryReader<R>) -> Result<usize, YpError>;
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
