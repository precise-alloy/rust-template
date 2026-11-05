//! Command-line argument parsing and execution for `rust-template`.

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use rust_template::{Config, Engine, Limit, OutputMode};

const USAGE: &str = "\
Usage: rust-template [OPTIONS] [ITEMS...]

Options:
  -m, --mode <summary|detailed>  Output format (default: summary)
  -l, --limit <N>                Maximum number of items (default: 64)
  -p, --prefix <PREFIX>          Optional label prefix for each item
  -h, --help                     Print this help message
  -V, --version                  Print version information
";

/// Parsed command-line action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CliAction {
    /// Print help text and exit cleanly.
    Help,
    /// Print crate version and exit cleanly.
    Version,
    /// Run the engine with the parsed configuration and input items.
    Run {
        /// Engine configuration built from CLI flags.
        config: Config,
        /// Positional items to process.
        items: Vec<String>,
    },
}

/// Runs the CLI using process arguments and standard streams.
pub(crate) fn run_cli() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    match execute(&args, &mut stdout, &mut stderr) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = writeln!(stderr, "error: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Parses arguments and writes output to `stdout` or returns a user-facing error.
pub(crate) fn execute(
    args: &[String],
    stdout: &mut impl Write,
    _stderr: &mut impl Write,
) -> Result<(), String> {
    match parse_args(args)? {
        CliAction::Help => {
            write!(stdout, "{USAGE}").map_err(|err| err.to_string())?;
            Ok(())
        }
        CliAction::Version => {
            writeln!(stdout, "rust-template {}", env!("CARGO_PKG_VERSION"))
                .map_err(|err| err.to_string())?;
            Ok(())
        }
        CliAction::Run { config, items } => {
            let engine = Engine::new(config);
            let report = engine.process(&items).map_err(|err| err.to_string())?;
            writeln!(stdout, "{}", report.render()).map_err(|err| err.to_string())?;
            Ok(())
        }
    }
}

/// Parses a slice of CLI arguments into a [`CliAction`].
pub(crate) fn parse_args(args: &[String]) -> Result<CliAction, String> {
    let mut config = Config::new();
    let mut items: Vec<String> = Vec::new();
    let mut index = 0;
    let mut positional_only = false;

    while index < args.len() {
        let arg = args[index].as_str();
        if positional_only {
            items.push(arg.to_owned());
            index += 1;
            continue;
        }
        match arg {
            "--" => {
                positional_only = true;
                index += 1;
            }
            "-h" | "--help" => return Ok(CliAction::Help),
            "-V" | "--version" => return Ok(CliAction::Version),
            "-m" | "--mode" => {
                let value = next_value(args, &mut index, arg)?;
                let mode = parse_mode(value)?;
                config.set_mode(mode);
            }
            "-l" | "--limit" => {
                let value = next_value(args, &mut index, arg)?;
                let parsed: usize = value
                    .parse()
                    .map_err(|_| format!("invalid limit `{value}`: expected positive integer"))?;
                let limit = Limit::try_new(parsed).map_err(|err| err.to_string())?;
                config.set_limit(limit);
            }
            "-p" | "--prefix" => {
                let value = next_value(args, &mut index, arg)?;
                config = config.prefix(value);
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown option `{arg}` (pass --help for usage)"));
            }
            _ => {
                items.push(arg.to_owned());
                index += 1;
            }
        }
    }

    Ok(CliAction::Run { config, items })
}

fn next_value<'a>(args: &'a [String], index: &mut usize, flag: &str) -> Result<&'a str, String> {
    let value_index = *index + 1;
    let Some(value) = args.get(value_index) else {
        return Err(format!("missing value for `{flag}`"));
    };
    *index = value_index + 1;
    Ok(value.as_str())
}

fn parse_mode(value: &str) -> Result<OutputMode, String> {
    match value {
        "summary" => Ok(OutputMode::Summary),
        "detailed" => Ok(OutputMode::Detailed),
        _ => Err(format!(
            "invalid mode `{value}`: expected `summary` or `detailed`"
        )),
    }
}
