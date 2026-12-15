//! Externalized unit tests for `rust-template-cli`.

use crate::cli::{self, CliAction};
use rust_template::{DEFAULT_LIMIT, OutputMode};

fn to_args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn parse_help_and_version_flags() {
    let help = cli::parse_args(to_args(&["--help"])).expect("help flag should parse");
    assert_eq!(help, CliAction::Help);

    let version = cli::parse_args(to_args(&["-V"])).expect("version flag should parse");
    assert_eq!(version, CliAction::Version);
}

#[test]
fn execute_renders_detailed_output_and_handles_double_dash() {
    let args = to_args(&[
        "--mode", "detailed", "--limit", "3", "--prefix", "item", "--", "-literal", "second",
    ]);
    let mut stdout: Vec<u8> = Vec::new();
    cli::execute(args, &mut stdout).expect("CLI execution should succeed");

    let rendered = String::from_utf8(stdout).expect("stdout is valid UTF-8");
    assert_eq!(
        rendered,
        "1. item:-literal\n2. item:second\nprocessed 2 item(s)\n"
    );
}

#[test]
fn help_stops_consuming_arguments_and_shows_the_configured_default() {
    let args = std::iter::once("--help".to_owned())
        .chain(std::iter::from_fn(|| panic!("help should short-circuit")));
    let mut out = Vec::new();
    cli::execute(args, &mut out).expect("help should print");
    let help = String::from_utf8(out).expect("UTF-8 usage");
    assert!(help.contains(&format!(
        "Maximum number of items (default: {DEFAULT_LIMIT})"
    )));
}

#[test]
fn execute_applies_late_flags_and_writes_nothing_on_input_errors() {
    let mut out = Vec::new();
    let args = to_args(&["one", "-m", "detailed", "two", "-l", "1"]);
    let err = cli::execute(args, &mut out).expect_err("late limit applies to all items");
    assert_eq!(err, "input count 2 exceeds configured limit 1");
    assert!(
        out.is_empty(),
        "invalid input must not emit a partial report"
    );
}

#[test]
fn parse_args_rejects_invalid_options_and_values() {
    let unknown = cli::parse_args(to_args(&["--unknown"])).expect_err("unknown flag must fail");
    assert!(
        unknown.contains("unknown option `--unknown`"),
        "unexpected error: {unknown}"
    );

    let bad_mode =
        cli::parse_args(to_args(&["--mode", "verbose"])).expect_err("invalid mode must fail");
    assert!(
        bad_mode.contains("invalid mode `verbose`"),
        "unexpected error: {bad_mode}"
    );

    let zero_limit = cli::parse_args(to_args(&["--limit", "0"])).expect_err("zero limit must fail");
    assert_eq!(zero_limit, "limit must be greater than zero");

    let missing_val =
        cli::parse_args(to_args(&["--prefix"])).expect_err("missing flag value must fail");
    assert_eq!(missing_val, "missing value for `--prefix`");

    let default_run = cli::parse_args(to_args(&["alpha"])).expect("positional arg should parse");
    if let CliAction::Run { config, items } = default_run {
        assert_eq!(config.mode(), OutputMode::Summary);
        assert_eq!(items, ["alpha"]);
    } else {
        panic!("expected CliAction::Run, got {default_run:?}");
    }
}
