//! bfreq: byte frequency table and Shannon entropy for a single file.

mod error;
mod table;

use std::env;
use std::fs::File;
use std::process::ExitCode;

use error::BfreqError;
use table::ByteTable;

const USAGE: &str = "\
usage: bfreq <file> [--top N]

  --top N     number of byte values to print (default 16)
  -h, --help  show this message and exit
";

/// Parsed command line for a normal run.
#[derive(Debug)]
struct Options {
    path: String,
    top: usize,
}

#[derive(Debug)]
enum Command {
    Run(Options),
    Help,
}

fn parse_top(value: &str) -> Result<usize, BfreqError> {
    value
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| BfreqError::InvalidTop(value.to_string()))
}

fn parse_args(argv: &[String]) -> Result<Command, BfreqError> {
    let mut path: Option<String> = None;
    let mut top = 16usize;
    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].as_str();
        if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        } else if arg == "--top" {
            let value = argv
                .get(i + 1)
                .ok_or_else(|| BfreqError::InvalidTop(String::from("missing value")))?;
            top = parse_top(value)?;
            i += 2;
        } else if let Some(value) = arg.strip_prefix("--top=") {
            top = parse_top(value)?;
            i += 1;
        } else if arg.starts_with('-') && arg.len() > 1 {
            return Err(BfreqError::UnknownFlag(arg.to_string()));
        } else {
            if path.is_some() {
                return Err(BfreqError::UnknownFlag(arg.to_string()));
            }
            path = Some(arg.to_string());
            i += 1;
        }
    }
    let path = path.ok_or(BfreqError::MissingInput)?;
    Ok(Command::Run(Options { path, top }))
}

fn run(argv: &[String]) -> Result<(), BfreqError> {
    let options = match parse_args(argv)? {
        Command::Help => {
            print!("{USAGE}");
            return Ok(());
        }
        Command::Run(options) => options,
    };
    let mut file = File::open(&options.path).map_err(|source| BfreqError::Io {
        path: options.path.clone(),
        source,
    })?;
    let table = ByteTable::from_reader(&mut file, &options.path)?;
    print!("{}", table::render(&table, options.top, &options.path));
    Ok(())
}

fn main() -> ExitCode {
    let argv: Vec<String> = env::args().skip(1).collect();
    match run(&argv) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("bfreq: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn defaults_to_sixteen_rows() {
        match parse_args(&args(&["data.bin"])).unwrap() {
            Command::Run(options) => {
                assert_eq!(options.top, 16);
                assert_eq!(options.path, "data.bin");
            }
            Command::Help => panic!("expected a run command"),
        }
    }

    #[test]
    fn accepts_equals_form() {
        match parse_args(&args(&["data.bin", "--top=4"])).unwrap() {
            Command::Run(options) => assert_eq!(options.top, 4),
            Command::Help => panic!("expected a run command"),
        }
    }

    #[test]
    fn rejects_zero_top() {
        let err = parse_args(&args(&["data.bin", "--top", "0"])).unwrap_err();
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn rejects_unknown_flag() {
        let err = parse_args(&args(&["--bogus", "data.bin"])).unwrap_err();
        assert_eq!(err.exit_code(), 2);
    }
}
