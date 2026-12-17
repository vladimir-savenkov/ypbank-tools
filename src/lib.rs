//! Чтение, запись, конвертация и сравнение банковских транзакций.
//!
//! Все форматы используют общее представление [`Transaction`], а API принимает
//! произвольные реализации [`Read`] и [`Write`].

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::io::{Read, Write};

mod bin_format;
mod compare;
mod csv_format;
mod error;
mod format;
mod model;
mod text_format;

pub use compare::{compare_transactions, Difference, TransactionField};
pub use error::Error;
pub use format::Format;
pub use model::{OperationKind, Transaction};

/// Читает все транзакции из источника в указанном формате.
///
/// Возвращает ошибку при некорректных данных, неизвестных значениях полей или
/// сбое источника. Порядок записей сохраняется.
pub fn read_transactions<R: Read>(reader: R, format: Format) -> Result<Vec<Transaction>, Error> {
    match format {
        Format::Csv => csv_format::read(reader),
        Format::Text => text_format::read(reader),
        Format::Bin => bin_format::read(reader),
    }
}

/// Записывает транзакции в приёмник в указанном формате.
///
/// Возвращает ошибку, если транзакция не соответствует ограничениям модели или
/// формата, либо если приёмник данных вернул ошибку.
pub fn write_transactions<W: Write>(
    writer: W,
    transactions: &[Transaction],
    format: Format,
) -> Result<(), Error> {
    match format {
        Format::Csv => csv_format::write(writer, transactions),
        Format::Text => text_format::write(writer, transactions),
        Format::Bin => bin_format::write(writer, transactions),
    }
}

/// Конвертирует данные через общее представление транзакций.
///
/// Чтение полностью завершается до записи результата, поэтому ошибка входных
/// данных не приводит к частично записанному выходу. Ошибки записи возвращаются.
pub fn convert<R: Read, W: Write>(
    reader: R,
    writer: W,
    input_format: Format,
    output_format: Format,
) -> Result<(), Error> {
    let transactions = read_transactions(reader, input_format)?;
    write_transactions(writer, &transactions, output_format)
}
