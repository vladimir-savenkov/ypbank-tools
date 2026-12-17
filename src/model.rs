use std::fmt;

use crate::{Error, Format};

/// Одна банковская операция в независимом от формата представлении.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    /// Дата операции в формате `YYYY-MM-DD`.
    pub date: String,
    /// Непустая категория операции.
    pub category: String,
    /// Вид операции: доход или расход.
    pub kind: OperationKind,
    /// Неотрицательная сумма в минорных денежных единицах.
    pub amount: u64,
}

/// Вид банковской операции.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    /// Поступление средств.
    Income,
    /// Списание средств.
    Expense,
}

impl OperationKind {
    /// Возвращает стабильное строковое обозначение вида операции.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "income" => Some(Self::Income),
            "expense" => Some(Self::Expense),
            _ => None,
        }
    }
}

impl fmt::Display for OperationKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl Transaction {
    pub(crate) fn parse(
        date: &str,
        category: &str,
        kind: &str,
        amount: &str,
        format: Format,
        record: usize,
    ) -> Result<Self, Error> {
        validate_date(date).map_err(|message| Error::invalid(format, Some(record), message))?;
        validate_category(category)
            .map_err(|message| Error::invalid(format, Some(record), message))?;

        let kind = OperationKind::parse(kind).ok_or_else(|| {
            Error::invalid(
                format,
                Some(record),
                format!("неизвестный тип операции `{kind}`; ожидается income или expense"),
            )
        })?;
        let amount = amount.parse::<u64>().map_err(|_| {
            Error::invalid(
                format,
                Some(record),
                format!("некорректная сумма `{amount}`; ожидается целое число от 0 до u64::MAX"),
            )
        })?;

        Ok(Self {
            date: date.to_owned(),
            category: category.to_owned(),
            kind,
            amount,
        })
    }

    pub(crate) fn validate(&self, format: Format, record: usize) -> Result<(), Error> {
        validate_date(&self.date)
            .map_err(|message| Error::invalid(format, Some(record), message))?;
        validate_category(&self.category)
            .map_err(|message| Error::invalid(format, Some(record), message))
    }
}

fn validate_date(date: &str) -> Result<(), String> {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return Err(format!(
            "некорректная дата `{date}`; ожидается формат YYYY-MM-DD"
        ));
    }

    let year = parse_number(&bytes[0..4]);
    let month = parse_number(&bytes[5..7]);
    let day = parse_number(&bytes[8..10]);
    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => 0,
    };

    if year == 0 || day == 0 || day > days_in_month {
        return Err(format!("некорректная календарная дата `{date}`"));
    }
    Ok(())
}

fn parse_number(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .fold(0, |value, byte| value * 10 + u32::from(byte - b'0'))
}

fn validate_category(category: &str) -> Result<(), String> {
    if category.is_empty() {
        return Err("категория не должна быть пустой".to_owned());
    }
    if category.trim() != category {
        return Err("категория не должна начинаться или заканчиваться пробелами".to_owned());
    }
    if category.chars().any(char::is_control) {
        return Err("категория не должна содержать управляющие символы".to_owned());
    }
    Ok(())
}
