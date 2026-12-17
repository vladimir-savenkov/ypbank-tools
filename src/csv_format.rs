use std::io::{BufRead, BufReader, Read, Write};

use crate::{Error, Format, Transaction};

const HEADER: &str = "date,category,kind,amount";

pub(crate) fn read<R: Read>(reader: R) -> Result<Vec<Transaction>, Error> {
    let mut lines = BufReader::new(reader).lines();
    let header = lines
        .next()
        .ok_or_else(|| Error::invalid(Format::Csv, None, "отсутствует обязательный заголовок"))??;
    if header != HEADER {
        return Err(Error::invalid(
            Format::Csv,
            None,
            format!("ожидается заголовок `{HEADER}`, получен `{header}`"),
        ));
    }

    let mut transactions = Vec::new();
    for (index, line) in lines.enumerate() {
        let line = line?;
        let record = index + 1;
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() != 4 {
            return Err(Error::invalid(
                Format::Csv,
                Some(record),
                format!(
                    "ожидается 4 поля, разделённых запятой, получено {}",
                    fields.len()
                ),
            ));
        }
        transactions.push(Transaction::parse(
            fields[0],
            fields[1],
            fields[2],
            fields[3],
            Format::Csv,
            record,
        )?);
    }
    Ok(transactions)
}

pub(crate) fn write<W: Write>(mut writer: W, transactions: &[Transaction]) -> Result<(), Error> {
    writeln!(writer, "{HEADER}")?;
    for (index, transaction) in transactions.iter().enumerate() {
        let record = index + 1;
        transaction.validate(Format::Csv, record)?;
        if transaction.category.contains(',') {
            return Err(Error::invalid(
                Format::Csv,
                Some(record),
                "категория в CSV не должна содержать запятую",
            ));
        }
        writeln!(
            writer,
            "{},{},{},{}",
            transaction.date, transaction.category, transaction.kind, transaction.amount
        )?;
    }
    Ok(())
}
