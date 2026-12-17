use std::str::FromStr;

use crate::Error;

/// Поддерживаемый формат сериализации транзакций.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// CSV с заголовком `date,category,kind,amount`.
    Csv,
    /// Текстовые записи, разделённые точкой с запятой.
    Text,
    /// Детерминированный бинарный формат YPBK версии 1.
    Bin,
}

impl Format {
    /// Возвращает короткое имя формата: `csv`, `text` или `bin`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Text => "text",
            Self::Bin => "bin",
        }
    }
}

impl FromStr for Format {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "csv" => Ok(Self::Csv),
            "text" => Ok(Self::Text),
            "bin" => Ok(Self::Bin),
            _ => Err(Error::UnknownFormat(value.to_owned())),
        }
    }
}
