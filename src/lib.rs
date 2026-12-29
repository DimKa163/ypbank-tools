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
use crate::format::{Format, Reader, Writer};
use crate::model::Transaction;
use std::fs::File;
use std::io::{stdout, Read, Write};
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
    let reader_format = define_format(src_path)?;
    let mut reader = create_reader(reader_format, File::open(src_path)?);
    let t = reader.read_all()?;
    let writer_format = define_format(dest_path)?;
    let mut writer = create_writer(writer_format, File::create(&dest_path)?);
    writer.write_all(t.as_slice())?;
    Ok(())
}

/// Конвертирует файл транзакций в stdout в явно выбранном формате.
///
/// Формат источника определяется по расширению. Все транзакции считываются
/// до начала записи; stdout содержит только данные, включая бинарные для BIN.
///
/// # Errors
///
/// Возвращает ошибку формата, чтения, разбора, записи или сброса stdout.
pub fn convert_to_stdout(src_path: &Path, format: Format) -> Result<(), YpError> {
    let reader_format = define_format(src_path)?;
    let transactions = create_reader(reader_format, File::open(src_path)?).read_all()?;
    let mut output = stdout().lock();
    create_writer(format, &mut output)
        .write_all(transactions.as_slice())?;
    output.flush()?;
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
    if left == right {
        return Err(YpError::InvalidSourceDestinationFile {
            src: left.to_path_buf(),
            dest: right.to_path_buf(),
        });
    }
    let l_f = define_format(left)?;
    let r_f = define_format(right)?;
    let mut reader_a = create_reader(l_f, File::open(left)?);
    let mut reader_b = create_reader(r_f, File::open(right)?);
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
pub fn create_reader<'a, R: Read + 'a>(f: Format, r: R) -> Box<dyn Reader<Transaction> + 'a> {
    match f {
        Format::Binary => Box::new(bin_format::BinaryReader::new(r)),
        Format::Text => Box::new(text_format::TextReader::new(r)),
        Format::Csv => Box::new(csv_format::CsvReader::new(r)),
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
pub fn create_writer<'a, W: Write+ 'a>(f: Format, w: W) -> Box<dyn Writer<Transaction> + 'a> {
    match f {
        Format::Binary => Box::new(bin_format::BinaryWriter::new(w)),
        Format::Text => Box::new(text_format::TextWriter::new(w)),
        Format::Csv => Box::new(csv_format::CsvWriter::new(w)),
    }
}

fn define_format(path: &Path) -> Result<Format, YpError> {
    let Some(left_ext) = path.extension().and_then(|ext| ext.to_str()) else {
        Err(YpError::InvalidFileExtension {
            path: path.to_path_buf(),
        })?
    };
    match left_ext {
        "csv" => Ok(Format::Csv),
        "txt" => Ok(Format::Text),
        "bin" => Ok(Format::Binary),
        _ => {
            Err(YpError::UnsupportedSource)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "ypbank-tests-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }

        fn write(&self, name: &str, data: &[Transaction]) -> PathBuf {
            let path = self.path(name);
            create_writer(define_format(&path).unwrap(), File::create(&path).unwrap())
                .write_all(data)
                .unwrap();
            path
        }

        fn read(&self, path: &Path) -> Vec<Transaction> {
            create_reader(define_format(path).unwrap(), File::open(path).unwrap())
                .read_all()
                .unwrap()
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn transactions() -> Vec<Transaction> {
        text_format::TextReader::new(
            &b"2026-04-01;salary;income;120000\n2026-04-02;rent;expense;40000\n"[..],
        )
        .read_all()
        .unwrap()
    }

    #[test]
    fn test_convert_to_same_path_should_fail() {
        let src = Path::new("test.bin");
        let dest = Path::new("test.bin");
        let result = convert(src, dest);
        assert!(matches!(
            result,
            Err(YpError::InvalidSourceDestinationFile { .. })
        ));
    }

    #[test]
    fn test_convert_src_without_extension_should_fail() {
        let src = Path::new("test");
        let dest = Path::new("test.txt");
        let result = convert(src, dest);
        assert!(matches!(result, Err(YpError::InvalidFileExtension { .. })));
    }

    #[test]
    fn test_convert_dest_without_extension_should_fail() {
        let dir = TestDir::new();
        let src = dir.write("source.bin", &[]);
        let dest = dir.path("destination");
        let result = convert(&src, &dest);
        assert!(matches!(result, Err(YpError::InvalidFileExtension { .. })));
        assert!(!dest.exists());
    }

    #[test]
    fn test_with_undefined_source_should_fail() {
        let src = Path::new("test.art");
        let dest = Path::new("test.txt");
        let result = convert(src, dest);
        assert!(matches!(result, Err(YpError::UnsupportedSource)))
    }

    #[test]
    fn test_with_undefined_destination_should_fail() {
        let dir = TestDir::new();
        let src = dir.write("source.txt", &[]);
        let dest = dir.path("destination.art");

        let result = convert(&src, &dest);
        assert!(matches!(result, Err(YpError::UnsupportedSource)));
    }

    #[test]
    fn readers_and_writers_support_all_formats() {
        let dir = TestDir::new();
        let expected = transactions();
        for ext in ["txt", "csv", "bin"] {
            let path = dir.path(&format!("transactions.{ext}"));
            let written = create_writer(
                define_format(&path).unwrap(),
                File::create(&path).unwrap(),
            )
            .write_all(&expected)
            .unwrap();
            assert_eq!(written as u64, fs::metadata(&path).unwrap().len());
            assert_eq!(dir.read(&path), expected);
        }
    }

    #[test]
    fn define_format_rejects_invalid_extensions() {
        let dir = TestDir::new();
        let no_ext = dir.path("transactions");
        assert!(
            matches!(define_format(&no_ext), Err(YpError::InvalidFileExtension { path }) if path == no_ext)
        );

        let unsupported = dir.path("transactions.json");
        assert!(matches!(
            define_format(&unsupported),
            Err(YpError::UnsupportedSource)
        ));
    }

    #[test]
    fn convert_propagates_file_errors() {
        let dir = TestDir::new();
        let source = dir.write("source.txt", &transactions());
        let destination = dir.path("destination.csv");
        let missing = dir.path("missing.txt");
        assert!(
            matches!(convert(&missing, &destination), Err(YpError::IoError(e)) if e.kind() == std::io::ErrorKind::NotFound)
        );
        assert!(!destination.exists());
        let missing_parent = dir.path("missing/output.txt");
        assert!(matches!(
            convert(&source, &missing_parent),
            Err(YpError::IoError(_))
        ));
    }

    #[test]
    fn convert_between_supported_formats() {
        let dir = TestDir::new();
        let expected = transactions();
        let mut src = dir.write("source.txt", &expected);
        for ext in ["csv", "bin", "txt"] {
            let dest = dir.path(&format!("destination.{ext}"));
            convert(&src, &dest).unwrap();
            assert_eq!(dir.read(&dest), expected);
            src = dest;
        }
    }

    #[test]
    fn convert_preserves_destination_on_invalid_input() {
        let dir = TestDir::new();
        let src = dir.path("source.txt");
        fs::write(&src, "invalid transaction\n").unwrap();
        let dest = dir.path("destination.csv");
        fs::write(&dest, "existing data").unwrap();

        assert!(matches!(convert(&src, &dest), Err(YpError::InvalidSchema)));
        assert_eq!(fs::read_to_string(&dest).unwrap(), "existing data");
    }

    #[test]
    fn compare_accepts_equal_files_in_different_formats() {
        let dir = TestDir::new();
        let data = transactions();
        let left = dir.write("left.txt", &data);
        for ext in ["txt", "csv", "bin"] {
            let right = dir.write(&format!("right.{ext}"), &data);
            compare(&left, &right).unwrap();
        }
    }

    #[test]
    fn compare_reports_count_mismatch() {
        let dir = TestDir::new();
        let data = transactions();
        let left = dir.write("left.txt", &data);
        let right = dir.write("right.csv", &data[..1]);
        assert!(matches!(
            compare(&left, &right),
            Err(YpError::TransactionCountMismatch)
        ));
    }

    #[test]
    fn compare_reports_first_mismatch_and_transactions() {
        let dir = TestDir::new();
        let original = transactions();
        let left = dir.write("left.txt", &original);
        let mut changed = original.clone();
        changed[1].amount = 1.into();
        let right = dir.write("right.csv", &changed);

        assert!(matches!(
            compare(&left, &right),
            Err(YpError::TransactionMismatch { pos: 1, t_a, t_b })
                if t_a == original[1] && t_b == changed[1]
        ));
    }

    #[test]
    fn compare_propagates_input_errors() {
        let dir = TestDir::new();
        let valid = dir.write("valid.txt", &transactions());
        let malformed = dir.path("malformed.txt");
        fs::write(&malformed, "invalid transaction\n").unwrap();
        assert!(matches!(
            compare(&valid, &malformed),
            Err(YpError::InvalidSchema)
        ));
        let missing = dir.path("missing.txt");
        assert!(matches!(
            compare(&missing, &valid),
            Err(YpError::IoError(_))
        ));
    }
}
