//! Derive-макросы сериализации транзакций в текстовый, CSV и бинарный форматы.
//!
//! Макросы форматов рассчитаны на структуры с именованными полями без
//! параметров обобщения. Порядок задаётся атрибутом `#[pos(order = N)]`:
//! поля сортируются по возрастанию `N`; без атрибута используется `-1`.
//! Текстовый разделитель задаётся через `#[text(sep = ";")]`,
//! CSV-разделитель — через `#[csv(sep = ",")]`. По умолчанию оба равны `,`.
//!
//! Сгенерированный код использует неквалифицированные имена: нужные трейты,
//! типы ввода-вывода и `YpError` должны быть импортированы в месте применения.
//! Макросы разбора текстовых форматов обрабатывают только поля `String`,
//! `OpKind` и `TransactionAmount`; поля других типов остаются без изменений.

mod text_format;
mod csv_format;
mod format;

mod bin_format;

use proc_macro::{TokenStream};
use quote::{quote};
use syn::{parse_macro_input, DeriveInput};

/// Генерирует реализацию `Delimited`, возвращающую `"hello"` из `delimiter`.
///
/// Трейт `Delimited` должен быть определён или импортирован в месте применения.
///
/// # Пример
///
/// ```
/// use ypbank_macros::Delimited;
///
/// trait Delimited {
///     fn delimiter(&self) -> String;
/// }
///
/// #[derive(Delimited)]
/// struct Example;
///
/// assert_eq!(Example.delimiter(), "hello");
/// ```
#[proc_macro_derive(Delimited)]
pub fn delimited(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let expanded = quote! {
        impl Delimited for #name {
            fn delimiter(&self) -> String {
                "hello".to_string()
            }
        }
    };
    TokenStream::from(expanded)
}

/// Генерирует `TextMarshaller<W>` для записи полей через `Display`.
///
/// Поддерживает `#[pos(order = N)]` и `#[text(sep = ";")]`.
/// Поля объединяются без экранирования, запись завершается `\n`.
/// Нужны имена `TextMarshaller`, `Write` и `YpError` в области видимости.
#[proc_macro_derive(TextMarshal, attributes(pos, text))]
pub fn derive_text_marshal(input: TokenStream) -> TokenStream {
    text_format::derive_marshal(input)
}

/// Генерирует `TextUnmarshaller<R>` для чтения одной строки с проверкой числа полей.
///
/// Поддерживает `#[pos(order = N)]` и `#[text(sep = ";")]`.
/// Поля обрезаются через `trim`; экранирование не поддерживается.
/// Нужны `TextUnmarshaller`, `Read`, `BufRead`, `BufReader`, `YpError`
/// и типы `OpKind` и `TransactionAmount`, если используются такие поля.
/// Возвращает число прочитанных байтов или `0` при конце потока.
#[proc_macro_derive(TextUnmarshal, attributes(pos, text))]
pub fn derive_text_unmarshal(input: TokenStream) -> TokenStream {
    text_format::derive_unmarshal(input)
}

/// Генерирует `Header` со строкой имён полей в порядке сериализации.
///
/// Поддерживает `#[pos(order = N)]` и `#[csv(sep = ",")]`.
/// Заголовок завершается `\n`. Трейт `Header` должен быть в области видимости.
#[proc_macro_derive(CsvHeader, attributes(pos, csv))]
pub fn derive_csv_header(input: TokenStream) -> TokenStream {
    csv_format::derive_header(input)
}

/// Генерирует `CsvMarshaller<W>` для записи одной строки CSV без заголовка.
///
/// Поддерживает `#[pos(order = N)]` и `#[csv(sep = ",")]`.
/// Поля выводятся через `Display` без экранирования, строка завершается `\n`.
/// Нужны имена `CsvMarshaller`, `Write` и `YpError` в области видимости.
#[proc_macro_derive(CsvMarshal, attributes(pos, csv))]
pub fn derive_csv_marshal(input: TokenStream) -> TokenStream {
    csv_format::derive_marshal(input)
}

/// Генерирует `CsvUnmarshaller<R>` для чтения одной строки CSV без заголовка.
///
/// Поддерживает `#[pos(order = N)]` и `#[csv(sep = ",")]`.
/// Проверяет число полей и обрезает их через `trim`, без обработки кавычек.
/// Нужны `CsvUnmarshaller`, `Read`, `BufRead`, `BufReader`, `YpError`
/// и типы `OpKind` и `TransactionAmount`, если используются такие поля.
/// Возвращает число прочитанных байтов или `0` при конце потока.
#[proc_macro_derive(CsvUnmarshal, attributes(pos, csv))]
pub fn derive_csv_unmarshal(input: TokenStream) -> TokenStream {
    csv_format::derive_unmarshal(input)
}
/// Генерирует `BinMarshaller<W>` для последовательной записи полей.
///
/// Порядок задаётся `#[pos(order = N)]`. Поля `String` записываются через
/// `BinaryWriter::write_string`, остальные должны реализовывать `BinMarshaller`.
/// Нужны `BinMarshaller`, `BinaryWriter`, `Write` и `YpError` в области видимости.
#[proc_macro_derive(BinMarshal, attributes(pos))]
pub fn derive_bin_marshal(input: TokenStream) -> TokenStream{
    bin_format::derive_marshal(input)
}

/// Генерирует `BinUnmarshaller<R>` для последовательного обновления полей.
///
/// Порядок задаётся `#[pos(order = N)]`. Поля `String` читаются через
/// `BinaryReader::read_string`, остальные должны реализовывать `BinUnmarshaller`.
/// Нужны `BinUnmarshaller`, `BinaryReader`, `Read` и `YpError` в области видимости.
/// Текущая реализация возвращает `0` при успешном чтении независимо от числа байтов.
#[proc_macro_derive(BinUnmarshal, attributes(pos))]
pub fn derive_bin_unmarshal(input: TokenStream) -> TokenStream{
    bin_format::derive_unmarshal(input)
}
