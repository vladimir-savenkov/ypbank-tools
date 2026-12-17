use std::fmt;
use std::io;

use crate::Format;

/// Ошибка чтения, записи или разбора транзакций.
#[derive(Debug)]
pub enum Error {
    /// Ошибка исходного источника или приёмника данных.
    Io(io::Error),
    /// Неизвестное имя формата, переданное пользователем.
    UnknownFormat(String),
    /// Данные не соответствуют выбранному формату или доменным правилам.
    InvalidData {
        /// Формат, при обработке которого возникла ошибка.
        format: Format,
        /// Номер записи с единицы; `None` означает ошибку заголовка или контейнера.
        record: Option<usize>,
        /// Конкретная причина ошибки.
        message: String,
    },
}

impl Error {
    pub(crate) fn invalid(
        format: Format,
        record: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self::InvalidData {
            format,
            record,
            message: message.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "ошибка ввода-вывода: {error}"),
            Self::UnknownFormat(format) => write!(
                formatter,
                "неизвестный формат `{format}`; поддерживаются csv, text и bin"
            ),
            Self::InvalidData {
                format,
                record: Some(record),
                message,
            } => write!(
                formatter,
                "некорректные данные {} в записи {record}: {message}",
                format.as_str()
            ),
            Self::InvalidData {
                format,
                record: None,
                message,
            } => write!(
                formatter,
                "некорректные данные {}: {message}",
                format.as_str()
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
