use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, Write};
use std::process::ExitCode;
use std::str::FromStr;

use ypbank_tools::{convert, Format};

const USAGE: &str = "Использование:\n  converter --from <csv|text|bin> --to <csv|text|bin> [ФАЙЛ|-]\n\nЕсли ФАЙЛ не указан или равен -, данные читаются из stdin. Результат пишется в stdout.";

struct Config {
    input_format: Format,
    output_format: Format,
    input_path: Option<String>,
}

enum Action {
    Run(Config),
    Help,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("converter: {error}");
            eprintln!("\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    match parse_args(env::args().skip(1))? {
        Action::Help => {
            println!("{USAGE}");
            Ok(())
        }
        Action::Run(config) => {
            let stdout = io::stdout();
            let mut output = stdout.lock();
            match config.input_path.as_deref() {
                None | Some("-") => {
                    let stdin = io::stdin();
                    convert(
                        stdin.lock(),
                        &mut output,
                        config.input_format,
                        config.output_format,
                    )?;
                }
                Some(path) => {
                    let input = File::open(path)?;
                    convert(
                        input,
                        &mut output,
                        config.input_format,
                        config.output_format,
                    )?;
                }
            }
            output.flush()?;
            Ok(())
        }
    }
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Action, String> {
    let mut input_format = None;
    let mut output_format = None;
    let mut input_path = None;
    let mut args = args;

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "-h" | "--help" => return Ok(Action::Help),
            "-f" | "--from" | "--input-format" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("для {argument} не указан формат"))?;
                input_format = Some(Format::from_str(&value).map_err(|error| error.to_string())?);
            }
            "-t" | "--to" | "--output-format" => {
                let value = args
                    .next()
                    .ok_or_else(|| format!("для {argument} не указан формат"))?;
                output_format = Some(Format::from_str(&value).map_err(|error| error.to_string())?);
            }
            _ if argument.starts_with('-') && argument != "-" => {
                return Err(format!("неизвестный аргумент `{argument}`"));
            }
            _ => {
                if input_path.replace(argument).is_some() {
                    return Err("указано больше одного входного файла".to_owned());
                }
            }
        }
    }

    Ok(Action::Run(Config {
        input_format: input_format.ok_or_else(|| "не указан входной формат (--from)".to_owned())?,
        output_format: output_format
            .ok_or_else(|| "не указан выходной формат (--to)".to_owned())?,
        input_path,
    }))
}
