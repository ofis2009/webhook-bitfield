use std::env;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

use bitfield_core::{decode, parse_fields, parse_value, render};

#[derive(Debug, PartialEq, Eq)]
struct Config {
    value: Option<String>,
    fields: Option<String>,
    stdin: bool,
    help: bool,
}

fn main() -> ExitCode {
    match parse_args(env::args().skip(1)) {
        Ok(config) if config.help => {
            print_help();
            ExitCode::SUCCESS
        }
        Ok(config) => match run(config) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(2)
            }
        },
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn parse_args<I>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = String>,
{
    let mut config = Config {
        value: None,
        fields: None,
        stdin: false,
        help: false,
    };
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => config.help = true,
            "--stdin" => config.stdin = true,
            "--fields" => {
                let value = args.next().ok_or("--fields needs a value")?;
                config.fields = Some(value);
            }
            _ if arg.starts_with("--fields=") => {
                config.fields = Some(arg["--fields=".len()..].to_string());
            }
            _ if arg.starts_with('-') && arg != "-" => {
                return Err(format!("unknown option: {arg}"));
            }
            _ => {
                if config.value.is_some() {
                    return Err("expected one value".to_string());
                }
                config.value = Some(arg);
            }
        }
    }

    Ok(config)
}

fn run(config: Config) -> Result<(), String> {
    let fields = config.fields.ok_or("missing --fields")?;
    let fields = parse_fields(&fields).map_err(|err| err.to_string())?;

    let use_stdin = config.stdin || config.value.as_deref() == Some("-");
    if use_stdin {
        read_stdin(&fields)
    } else {
        let raw = config.value.ok_or("missing value")?;
        let value = parse_value(&raw)?;
        println!("{}", render(value, &decode(value, &fields)));
        Ok(())
    }
}

fn read_stdin(fields: &[bitfield_core::Field]) -> Result<(), String> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let mut seen = 0usize;

    for line in reader.lines() {
        let line = line.map_err(|err| format!("stdin read failed: {err}"))?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let value = parse_value(line)?;
        println!("{}", render(value, &decode(value, fields)));
        seen += 1;
    }

    if seen == 0 {
        return Err("no values on stdin".to_string());
    }
    Ok(())
}

fn print_help() {
    println!("Usage: bitfield <value> --fields <name[,name...]> [--stdin]");
    println!();
    println!("Decode a u64 bitfield into named fields.");
    println!("Use '-' as the value, or pass --stdin, to read one value per line.");
    println!("Explicit bits: name@3. Implicit bits start at 0 and move upward.");
}
