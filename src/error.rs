use crate::model::{Transaction};
use std::fmt::{Display, Formatter};
use std::path::PathBuf;
use std::string::FromUtf8Error;

/// Ошибка чтения, записи, преобразования или сравнения транзакций.
#[derive(Debug)]
pub enum YpError {
    /// У пути отсутствует расширение или оно не представимо в UTF-8.
    InvalidFileExtension {
        /// Путь, для которого не удалось прочитать расширение.
        path: PathBuf,
    },
    /// Формат источника или назначения не поддерживается.
    UnsupportedSource,
    /// Пути источника и назначения совпадают.
    InvalidSourceDestinationFile {
        /// Путь исходного файла.
        src: PathBuf,
        /// Путь файла назначения.
        dest: PathBuf,
    },
    /// Ошибка файловой системы или потока ввода-вывода.
    IoError(std::io::Error),
    /// Неверное число полей, длина строки или количество бинарных записей.
    InvalidSchema,
    /// Неизвестное строковое представление вида операции.
    InvalidOperation(String),
    /// Ошибка преобразования значения, включая неверный UTF-8.
    ConvertData(String),
    /// Сравниваемые коллекции содержат разное количество транзакций.
    TransactionCountMismatch,
    /// Первая пара несовпадающих транзакций в коллекциях одинаковой длины.
    TransactionMismatch {
        /// Индекс различия, начиная с нуля.
        pos: usize,
        /// Транзакция из левой коллекции.
        t_a: Transaction,
        /// Транзакция из правой коллекции.
        t_b: Transaction,
    },
}

impl std::error::Error for YpError {}

impl From<std::io::Error> for YpError {
    fn from(err: std::io::Error) -> Self {
        Self::IoError(err)
    }
}
impl From<FromUtf8Error> for YpError {
    fn from(err: FromUtf8Error) -> Self {
        Self::ConvertData(err.to_string())
    }
}
impl Display for YpError {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            YpError::InvalidFileExtension { path } => {
                write!(f, "invalid file extension: {}", path.display())
            }
            YpError::UnsupportedSource => {
                write!(f, "unsupported source")
            }
            YpError::IoError(err) => {
                write!(f, "failed to open file: {}", err)
            }
            YpError::ConvertData(message) => {
                write!(f, "{}", message)
            }
            YpError::InvalidOperation(message) => {
                write!(f, "invalid operation {}", message)
            }
            YpError::InvalidSchema => {
                write!(f, "invalid schema")
            }
            YpError::TransactionCountMismatch => {
                write!(f, "transaction count mismatch")
            }
            YpError::InvalidSourceDestinationFile { src, dest } => {
                write!(
                    f,
                    "invalid source destination file (src: {}, dest: {})",
                    src.display(),
                    dest.display()
                )
            }
            YpError::TransactionMismatch { pos, t_a, t_b } => {
                write!(
                    f,
                    "transaction mismatch at position {}: transaction: {} != {}",
                    pos, t_a, t_b
                )
            }
        }
    }
}
