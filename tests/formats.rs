use std::error::Error;
use std::io::Cursor;

use ypbank_tools::{
    Difference, Format, OperationKind, Transaction, TransactionField, compare_transactions,
    convert, read_transactions, write_transactions,
};

const CSV: &str =
    "date,category,kind,amount\n2026-04-01,salary,income,120000\n2026-04-02,rent,expense,40000\n";
const TEXT: &str = "2026-04-01;salary;income;120000\n2026-04-02;rent;expense;40000\n";

fn sample_transactions() -> Vec<Transaction> {
    vec![
        Transaction {
            date: "2026-04-01".to_owned(),
            category: "salary".to_owned(),
            kind: OperationKind::Income,
            amount: 120_000,
        },
        Transaction {
            date: "2026-04-02".to_owned(),
            category: "rent".to_owned(),
            kind: OperationKind::Expense,
            amount: 40_000,
        },
    ]
}

#[test]
fn parses_csv() -> Result<(), Box<dyn Error>> {
    let transactions = read_transactions(Cursor::new(CSV), Format::Csv)?;
    assert_eq!(transactions, sample_transactions());
    Ok(())
}

#[test]
fn parses_text_through_cursor() -> Result<(), Box<dyn Error>> {
    let transactions = read_transactions(Cursor::new(TEXT.as_bytes()), Format::Text)?;
    assert_eq!(transactions, sample_transactions());
    Ok(())
}

#[test]
fn parses_bin_after_round_trip() -> Result<(), Box<dyn Error>> {
    let expected = sample_transactions();
    let mut bytes = Vec::new();
    write_transactions(&mut bytes, &expected, Format::Bin)?;
    let actual = read_transactions(Cursor::new(bytes), Format::Bin)?;
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn binary_encoding_is_deterministic() -> Result<(), Box<dyn Error>> {
    let transaction = Transaction {
        date: "2026-04-01".to_owned(),
        category: "salary".to_owned(),
        kind: OperationKind::Income,
        amount: 120_000,
    };
    let mut bytes = Vec::new();
    write_transactions(&mut bytes, &[transaction], Format::Bin)?;

    let mut expected = b"YPBK\x01\x01\x00\x00\x002026-04-01\x06\x00\x00\x00salary\x00".to_vec();
    expected.extend_from_slice(&120_000_u64.to_le_bytes());
    assert_eq!(bytes, expected);
    Ok(())
}

#[test]
fn rejects_invalid_csv_kind() {
    let input = "date,category,kind,amount\n2026-04-01,salary,other,120000\n";
    let result = read_transactions(Cursor::new(input), Format::Csv);
    assert!(matches!(
        result,
        Err(ypbank_tools::Error::InvalidData {
            format: Format::Csv,
            record: Some(1),
            ..
        })
    ));
}

#[test]
fn rejects_missing_csv_header() {
    let result = read_transactions(Cursor::new(TEXT), Format::Csv);
    assert!(matches!(
        result,
        Err(ypbank_tools::Error::InvalidData {
            format: Format::Csv,
            record: None,
            ..
        })
    ));
}

#[test]
fn rejects_malformed_text_record() {
    let result = read_transactions(Cursor::new("2026-04-01;salary;120000\n"), Format::Text);
    assert!(matches!(
        result,
        Err(ypbank_tools::Error::InvalidData {
            format: Format::Text,
            record: Some(1),
            ..
        })
    ));
}

#[test]
fn rejects_invalid_calendar_date() {
    let result = read_transactions(
        Cursor::new("2026-02-29;salary;income;120000\n"),
        Format::Text,
    );
    assert!(result.is_err());
}

#[test]
fn rejects_bin_with_bad_magic() {
    let result = read_transactions(Cursor::new(b"NOPE\x01\x00\x00\x00\x00"), Format::Bin);
    assert!(matches!(
        result,
        Err(ypbank_tools::Error::InvalidData {
            format: Format::Bin,
            record: None,
            ..
        })
    ));
}

#[test]
fn rejects_truncated_bin_record() -> Result<(), Box<dyn Error>> {
    let mut bytes = Vec::new();
    write_transactions(&mut bytes, &sample_transactions(), Format::Bin)?;
    bytes.pop();
    let result = read_transactions(Cursor::new(bytes), Format::Bin);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn rejects_trailing_bin_bytes() -> Result<(), Box<dyn Error>> {
    let mut bytes = Vec::new();
    write_transactions(&mut bytes, &sample_transactions(), Format::Bin)?;
    bytes.push(0);
    let result = read_transactions(Cursor::new(bytes), Format::Bin);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn converts_csv_to_text_through_bin() -> Result<(), Box<dyn Error>> {
    let mut binary = Vec::new();
    convert(Cursor::new(CSV), &mut binary, Format::Csv, Format::Bin)?;

    let mut text = Vec::new();
    convert(Cursor::new(binary), &mut text, Format::Bin, Format::Text)?;
    assert_eq!(String::from_utf8(text)?, TEXT);
    Ok(())
}

#[test]
fn comparer_accepts_equal_transactions() {
    let left = sample_transactions();
    let right = sample_transactions();
    assert_eq!(compare_transactions(&left, &right), None);
}

#[test]
fn comparer_reports_first_different_field() {
    let left = sample_transactions();
    let mut right = sample_transactions();
    right[1].amount = 6_500;

    let difference = compare_transactions(&left, &right);
    assert_eq!(
        difference,
        Some(Difference::Field {
            position: 2,
            field: TransactionField::Amount,
            left: "40000".to_owned(),
            right: "6500".to_owned(),
        })
    );
    assert_eq!(
        difference.map(|value| value.to_string()),
        Some("Транзакции отличаются на позиции 2: amount: 40000 != 6500".to_owned())
    );
}

#[test]
fn comparer_rejects_different_counts() {
    let left = sample_transactions();
    let right = Vec::new();
    assert_eq!(
        compare_transactions(&left, &right),
        Some(Difference::Count { left: 2, right: 0 })
    );
}
