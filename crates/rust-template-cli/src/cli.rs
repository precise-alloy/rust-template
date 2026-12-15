//! Command-line argument parsing and execution for `rust-template`.

use std::env;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use rust_template::{Config, DEFAULT_LIMIT, Engine, Limit, OutputMode};

fn write_help(stdout: &mut impl Write) -> io::Result<()> {
    write!(
        stdout,
        "\
Usage: rust-template [OPTIONS] [ITEMS...]

Options:
  -m, --mode <summary|detailed>  Output format (default: summary)
  -l, --limit <N>                Maximum number of items (default: {DEFAULT_LIMIT})
  -p, --prefix <PREFIX>          Optional label prefix for each item
  -h, --help                     Print this help message
  -V, --version                  Print version information
"
    )
}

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
    let mut stdout = BufWriter::new(io::stdout().lock());
    match execute(env::args().skip(1), &mut stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = writeln!(io::stderr().lock(), "error: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Parses arguments and writes output to `stdout` or returns a user-facing error.
pub(crate) fn execute(
    args: impl IntoIterator<Item = String>,
    stdout: &mut impl Write,
) -> Result<(), String> {
    match parse_args(args)? {
        CliAction::Help => write_help(stdout),
        CliAction::Version => writeln!(stdout, "rust-template {}", env!("CARGO_PKG_VERSION")),
        CliAction::Run { config, items } => {
            let report = Engine::new(config)
                .process(items)
                .map_err(|err| err.to_string())?;
            writeln!(stdout, "{report}")
        }
    }
    .and_then(|()| stdout.flush())
    .map_err(|err| err.to_string())
}

/// Parses CLI arguments into a [`CliAction`].
pub(crate) fn parse_args(args: impl IntoIterator<Item = String>) -> Result<CliAction, String> {
    let mut config = Config::new();
    let mut items = Vec::new();
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value for `{arg}`"))
        };
        match arg.as_str() {
            "--" => {
                items.extend(args);
                break;
            }
            "-h" | "--help" => return Ok(CliAction::Help),
            "-V" | "--version" => return Ok(CliAction::Version),
            "-m" | "--mode" => {
                config.set_mode(parse_mode(&value()?)?);
            }
            "-l" | "--limit" => {
                let value = value()?;
                let parsed: usize = value
                    .parse()
                    .map_err(|_| format!("invalid limit `{value}`: expected positive integer"))?;
                let limit = Limit::try_new(parsed).map_err(|err| err.to_string())?;
                config.set_limit(limit);
            }
            "-p" | "--prefix" => {
                config = config.prefix(&value()?);
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown option `{arg}` (pass --help for usage)"));
            }
            _ => items.push(arg),
        }
    }

    Ok(CliAction::Run { config, items })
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
