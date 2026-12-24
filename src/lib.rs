//! Чтение, запись, конвертация и сравнение финансовых транзакций.
//!
//! Поддерживаются файлы с расширениями `txt`, `csv` и `bin`.
//! Для работы с произвольными потоками используйте типы из модулей форматов
//! и трейты [`Reader`] и [`Writer`].
//!
//! # Пример
//!
//! ```
//! use ypbank_tools::csv_format::CsvWriter;
//! use ypbank_tools::format::{Reader, Writer};
//! use ypbank_tools::text_format::TextReader;
//!
//! let mut reader = TextReader::new(&b"2026-04-01;salary;income;120000\n"[..]);
//! let transactions = reader.read_all()?;
//! let mut output = Vec::new();
//! CsvWriter::new(&mut output).write_all(&transactions)?;
//! assert_eq!(output, b"date,category,kind,amount\n2026-04-01,salary,income,120000\n");
//! # Ok::<(), ypbank_tools::error::YpError>(())
//! ```

use crate::compare::compare_internal;
use crate::error::YpError;
use crate::format::{Reader, Writer};
use crate::model::Transaction;
use std::fs::File;
use std::path::Path;

/// Бинарный формат с числами в порядке little-endian и строками UTF-8.
pub mod bin_format;
/// CSV с заголовком и полями, разделёнными запятыми, без экранирования.
pub mod csv_format;
/// Транзакция, вид операции и целочисленная сумма.
pub mod model;

mod compare;
/// Ошибки ввода-вывода, преобразования и сравнения транзакций.
pub mod error;
/// Общие интерфейсы чтения и записи коллекций.
pub mod format;
/// Текстовый формат без заголовка с разделителем `;`.
pub mod text_format;

/// Конвертирует файл транзакций, определяя форматы по расширениям путей.
///
/// Поддерживаются расширения `txt`, `csv` и `bin` в нижнем регистре.
/// Все транзакции считываются в память до создания выходного файла.
/// Существующий файл назначения перезаписывается. Проверяется только равенство
/// путей, поэтому разные пути к одному файлу не обнаруживаются.
/// При неподдерживаемом формате назначения файл может быть создан или очищен
/// до возврата ошибки.
///
/// # Errors
///
/// Возвращает [`YpError`] при совпадении путей, отсутствии расширения,
/// неподдерживаемом формате, ошибке чтения, разбора или записи.
///
/// # Пример
///
/// ```no_run
/// use std::path::Path;
///
/// ypbank_tools::convert(Path::new("transactions.csv"), Path::new("transactions.txt"))?;
/// # Ok::<(), ypbank_tools::error::YpError>(())
/// ```
pub fn convert(src_path: &Path, dest_path: &Path) -> Result<(), YpError> {
    if src_path == dest_path {
        return Err(YpError::InvalidSourceDestinationFile {
            src: src_path.to_path_buf(),
            dest: dest_path.to_path_buf(),
        });
    }
    let src_ext = read_ext(src_path)?;
    let dst_ext = read_ext(dest_path)?;
    let source = File::open(src_path)?;
    let mut reader = create_reader(src_ext, source)?;
    let t = reader.read_all()?;

    let destination = File::create(dest_path)?;
    let mut writer = create_writer(dst_ext, destination)?;
    writer.write_all(t.as_slice())?;
    Ok(())
}

/// Сравнивает количество, порядок и все поля транзакций двух файлов.
///
/// Форматы файлов могут различаться и определяются по расширениям `txt`,
/// `csv` или `bin` в нижнем регистре. Оба файла полностью считываются в память.
///
/// # Errors
///
/// Возвращает [`YpError::TransactionCountMismatch`] при разном количестве записей
/// или [`YpError::TransactionMismatch`] с индексом первого различия, начиная с нуля.
/// Также возвращает ошибки расширения, формата, ввода-вывода и разбора данных.
pub fn compare(left: &Path, right: &Path) -> Result<(), YpError> {
    let left_ext = read_ext(left)?;
    let right_ext = read_ext(right)?;
    let file_a = File::open(left)?;
    let file_b = File::open(right)?;
    let mut reader_a = create_reader(left_ext, file_a)?;
    let mut reader_b = create_reader(right_ext, file_b)?;
    let a = reader_a.read_all()?;
    let b = reader_b.read_all()?;
    compare_internal(&a, &b)
}
/// Создаёт читатель транзакций, принимая владение открытым файлом.
///
/// `src` — расширение без точки: `"txt"`, `"csv"` или `"bin"`.
/// Чтение начинается с текущей позиции файла при вызове [`Reader::read_all`].
///
/// # Errors
///
/// Возвращает [`YpError::UnsupportedSource`] для другого значения `src`.
pub fn create_reader(src: &str, file: File) -> Result<Box<dyn Reader<Transaction>>, YpError> {
    match src {
        "bin" => Ok(Box::new(bin_format::BinaryReader::new(file))),
        "txt" => Ok(Box::new(text_format::TextReader::new(file))),
        "csv" => Ok(Box::new(csv_format::CsvReader::new(file))),
        _ => Err(YpError::UnsupportedSource),
    }
}

/// Создаёт писатель транзакций, принимая владение открытым файлом.
///
/// `dest` — расширение без точки: `"txt"`, `"csv"` или `"bin"`.
/// Запись начинается с текущей позиции файла при вызове [`Writer::write_all`].
///
/// # Errors
///
/// Возвращает [`YpError::UnsupportedSource`] для другого значения `dest`.
pub fn create_writer(dest: &str, file: File) -> Result<Box<dyn Writer<Transaction>>, YpError> {
    match dest {
        "bin" => Ok(Box::new(bin_format::BinaryWriter::new(file))),
        "txt" => Ok(Box::new(text_format::TextWriter::new(file))),
        "csv" => Ok(Box::new(csv_format::CsvWriter::new(file))),
        _ => Err(YpError::UnsupportedSource),
    }
}

fn read_ext(path: &Path) -> Result<&str, YpError> {
    let Some(left_ext) = path.extension().and_then(|ext| ext.to_str()) else {
        Err(YpError::InvalidFileExtension {
            path: path.to_path_buf(),
        })?
    };
    Ok(left_ext)
}
