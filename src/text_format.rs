use std::io::{BufRead, BufReader, Read, Write};

use crate::{Error, Format, Transaction};

pub(crate) fn read<R: Read>(reader: R) -> Result<Vec<Transaction>, Error> {
    let mut transactions = Vec::new();
    for (index, line) in BufReader::new(reader).lines().enumerate() {
        let line = line?;
        let record = index + 1;
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        if fields.len() != 4 {
            return Err(Error::invalid(
                Format::Text,
                Some(record),
                format!(
                    "ожидается 4 поля, разделённых точкой с запятой, получено {}",
                    fields.len()
                ),
            ));
        }
        transactions.push(Transaction::parse(
            fields[0],
            fields[1],
            fields[2],
            fields[3],
            Format::Text,
            record,
        )?);
    }
    Ok(transactions)
}

pub(crate) fn write<W: Write>(mut writer: W, transactions: &[Transaction]) -> Result<(), Error> {
    for (index, transaction) in transactions.iter().enumerate() {
        let record = index + 1;
        transaction.validate(Format::Text, record)?;
        if transaction.category.contains(';') {
            return Err(Error::invalid(
                Format::Text,
                Some(record),
                "категория в text не должна содержать точку с запятой",
            ));
        }
        writeln!(
            writer,
            "{};{};{};{}",
            transaction.date, transaction.category, transaction.kind, transaction.amount
        )?;
    }
    Ok(())
}
