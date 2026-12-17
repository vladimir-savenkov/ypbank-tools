use std::env;
use std::error::Error;
use std::fs::File;
use std::process::ExitCode;
use std::str::FromStr;

use ypbank_tools::{Format, compare_transactions, read_transactions};

const USAGE: &str = "Использование:\n  comparer --left-format <csv|text|bin> --right-format <csv|text|bin> <ЛЕВЫЙ_ФАЙЛ> <ПРАВЫЙ_ФАЙЛ>\n\nКоды выхода: 0 — данные совпадают, 1 — найдено различие, 2 — ошибка запуска или парсинга.";

struct Config {
    left_format: Format,
    right_format: Format,
    left_path: String,
    right_path: String,
}

enum Action {
    Run(Config),
    Help,
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("comparer: {error}");
            eprintln!("\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool, Box<dyn Error>> {
    let config = match parse_args(env::args().skip(1))? {
        Action::Help => {
            println!("{USAGE}");
            return Ok(true);
        }
        Action::Run(config) => config,
    };

    let left = read_transactions(File::open(&config.left_path)?, config.left_format)?;
    let right = read_transactions(File::open(&config.right_path)?, config.right_format)?;

    if let Some(difference) = compare_transactions(&left, &right) {
        println!("{difference}");
        Ok(false)
    } else {
        println!("Транзакции совпадают: {} записей.", left.len());
        Ok(true)
    }
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Action, String> {
    let mut left_format = None;
    let mut right_format = None;
    let mut paths = Vec::new();
    let mut args = args;

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "-h" | "--help" => return Ok(Action::Help),
            "--left-format" => {
                let value = args
                    .next()
                    .ok_or_else(|| "для --left-format не указан формат".to_owned())?;
                left_format = Some(Format::from_str(&value).map_err(|error| error.to_string())?);
            }
            "--right-format" => {
                let value = args
                    .next()
                    .ok_or_else(|| "для --right-format не указан формат".to_owned())?;
                right_format = Some(Format::from_str(&value).map_err(|error| error.to_string())?);
            }
            _ if argument.starts_with('-') => {
                return Err(format!("неизвестный аргумент `{argument}`"));
            }
            _ => paths.push(argument),
        }
    }

    if paths.len() != 2 {
        return Err(format!(
            "ожидается два файла для сравнения, получено {}",
            paths.len()
        ));
    }
    let right_path = paths
        .pop()
        .ok_or_else(|| "не указан правый файл".to_owned())?;
    let left_path = paths
        .pop()
        .ok_or_else(|| "не указан левый файл".to_owned())?;

    Ok(Action::Run(Config {
        left_format: left_format
            .ok_or_else(|| "не указан формат левого файла (--left-format)".to_owned())?,
        right_format: right_format
            .ok_or_else(|| "не указан формат правого файла (--right-format)".to_owned())?,
        left_path,
        right_path,
    }))
}
