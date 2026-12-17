use std::fmt;

use crate::Transaction;

/// Поле транзакции, в котором обнаружено различие.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionField {
    /// Дата операции.
    Date,
    /// Категория операции.
    Category,
    /// Вид операции.
    Kind,
    /// Сумма операции.
    Amount,
}

impl fmt::Display for TransactionField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Date => "date",
            Self::Category => "category",
            Self::Kind => "kind",
            Self::Amount => "amount",
        };
        formatter.write_str(name)
    }
}

/// Первое различие между двумя упорядоченными списками транзакций.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Difference {
    /// Списки содержат разное количество записей.
    Count {
        /// Количество записей в первом списке.
        left: usize,
        /// Количество записей во втором списке.
        right: usize,
    },
    /// Значения одного поля различаются; позиция нумеруется с единицы.
    Field {
        /// Позиция различающейся транзакции с единицы.
        position: usize,
        /// Поле, в котором найдено различие.
        field: TransactionField,
        /// Значение из первого списка.
        left: String,
        /// Значение из второго списка.
        right: String,
    },
}

impl fmt::Display for Difference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Count { left, right } => write!(
                formatter,
                "Количество транзакций отличается: {left} != {right}"
            ),
            Self::Field {
                position,
                field,
                left,
                right,
            } => write!(
                formatter,
                "Транзакции отличаются на позиции {position}: {field}: {left} != {right}"
            ),
        }
    }
}

/// Сравнивает транзакции по порядку и возвращает первое различие.
///
/// Сначала проверяется количество записей, затем все поля каждой пары. `None`
/// означает полное совпадение списков.
pub fn compare_transactions(left: &[Transaction], right: &[Transaction]) -> Option<Difference> {
    if left.len() != right.len() {
        return Some(Difference::Count {
            left: left.len(),
            right: right.len(),
        });
    }

    left.iter()
        .zip(right)
        .enumerate()
        .find_map(|(index, (left, right))| compare_transaction(left, right, index + 1))
}

fn compare_transaction(
    left: &Transaction,
    right: &Transaction,
    position: usize,
) -> Option<Difference> {
    if left.date != right.date {
        return Some(field_difference(
            position,
            TransactionField::Date,
            &left.date,
            &right.date,
        ));
    }
    if left.category != right.category {
        return Some(field_difference(
            position,
            TransactionField::Category,
            &left.category,
            &right.category,
        ));
    }
    if left.kind != right.kind {
        return Some(field_difference(
            position,
            TransactionField::Kind,
            left.kind.as_str(),
            right.kind.as_str(),
        ));
    }
    if left.amount != right.amount {
        return Some(field_difference(
            position,
            TransactionField::Amount,
            &left.amount.to_string(),
            &right.amount.to_string(),
        ));
    }
    None
}

fn field_difference(
    position: usize,
    field: TransactionField,
    left: &str,
    right: &str,
) -> Difference {
    Difference::Field {
        position,
        field,
        left: left.to_owned(),
        right: right.to_owned(),
    }
}
