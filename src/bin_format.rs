use std::io::{self, Read, Write};

use crate::{Error, Format, OperationKind, Transaction};

const MAGIC: &[u8; 4] = b"YPBK";
const VERSION: u8 = 1;
const DATE_LEN: usize = 10;

pub(crate) fn read<R: Read>(mut reader: R) -> Result<Vec<Transaction>, Error> {
    let mut magic = [0_u8; 4];
    read_exact(&mut reader, &mut magic, None, "магического заголовка")?;
    if &magic != MAGIC {
        return Err(Error::invalid(
            Format::Bin,
            None,
            "неверный магический заголовок; ожидается YPBK",
        ));
    }

    let version = read_u8(&mut reader, None, "версии формата")?;
    if version != VERSION {
        return Err(Error::invalid(
            Format::Bin,
            None,
            format!("неподдерживаемая версия {version}; поддерживается только {VERSION}"),
        ));
    }

    let count = read_u32(&mut reader, None, "количества записей")? as usize;
    let mut transactions = Vec::with_capacity(count.min(1024));
    for index in 0..count {
        let record = index + 1;
        let mut date_bytes = [0_u8; DATE_LEN];
        read_exact(&mut reader, &mut date_bytes, Some(record), "даты")?;
        let date = std::str::from_utf8(&date_bytes).map_err(|_| {
            Error::invalid(Format::Bin, Some(record), "дата не является ASCII/UTF-8")
        })?;

        let category_len = read_u32(&mut reader, Some(record), "длины категории")? as usize;
        let mut category_bytes = vec![0_u8; category_len];
        read_exact(&mut reader, &mut category_bytes, Some(record), "категории")?;
        let category = String::from_utf8(category_bytes).map_err(|_| {
            Error::invalid(
                Format::Bin,
                Some(record),
                "категория не является корректным UTF-8",
            )
        })?;

        let kind = match read_u8(&mut reader, Some(record), "типа операции")? {
            0 => OperationKind::Income,
            1 => OperationKind::Expense,
            value => {
                return Err(Error::invalid(
                    Format::Bin,
                    Some(record),
                    format!("неизвестный код типа операции {value}; ожидается 0 или 1"),
                ));
            }
        };
        let amount = read_u64(&mut reader, Some(record), "суммы")?;
        transactions.push(Transaction::parse(
            date,
            &category,
            kind.as_str(),
            &amount.to_string(),
            Format::Bin,
            record,
        )?);
    }

    let mut trailing = [0_u8; 1];
    if reader.read(&mut trailing)? != 0 {
        return Err(Error::invalid(
            Format::Bin,
            None,
            "после последней записи обнаружены лишние байты",
        ));
    }
    Ok(transactions)
}

pub(crate) fn write<W: Write>(mut writer: W, transactions: &[Transaction]) -> Result<(), Error> {
    let count = u32::try_from(transactions.len()).map_err(|_| {
        Error::invalid(
            Format::Bin,
            None,
            "количество записей превышает максимум u32::MAX",
        )
    })?;
    writer.write_all(MAGIC)?;
    writer.write_all(&[VERSION])?;
    writer.write_all(&count.to_le_bytes())?;

    for (index, transaction) in transactions.iter().enumerate() {
        let record = index + 1;
        transaction.validate(Format::Bin, record)?;
        let category_len = u32::try_from(transaction.category.len()).map_err(|_| {
            Error::invalid(
                Format::Bin,
                Some(record),
                "длина категории превышает максимум u32::MAX",
            )
        })?;
        writer.write_all(transaction.date.as_bytes())?;
        writer.write_all(&category_len.to_le_bytes())?;
        writer.write_all(transaction.category.as_bytes())?;
        writer.write_all(&[match transaction.kind {
            OperationKind::Income => 0,
            OperationKind::Expense => 1,
        }])?;
        writer.write_all(&transaction.amount.to_le_bytes())?;
    }
    Ok(())
}

fn read_u8<R: Read>(reader: &mut R, record: Option<usize>, context: &str) -> Result<u8, Error> {
    let mut bytes = [0_u8; 1];
    read_exact(reader, &mut bytes, record, context)?;
    Ok(bytes[0])
}

fn read_u32<R: Read>(reader: &mut R, record: Option<usize>, context: &str) -> Result<u32, Error> {
    let mut bytes = [0_u8; 4];
    read_exact(reader, &mut bytes, record, context)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_u64<R: Read>(reader: &mut R, record: Option<usize>, context: &str) -> Result<u64, Error> {
    let mut bytes = [0_u8; 8];
    read_exact(reader, &mut bytes, record, context)?;
    Ok(u64::from_le_bytes(bytes))
}

fn read_exact<R: Read>(
    reader: &mut R,
    buffer: &mut [u8],
    record: Option<usize>,
    context: &str,
) -> Result<(), Error> {
    reader.read_exact(buffer).map_err(|error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            Error::invalid(
                Format::Bin,
                record,
                format!("неожиданный конец данных при чтении {context}"),
            )
        } else {
            Error::Io(error)
        }
    })
}
