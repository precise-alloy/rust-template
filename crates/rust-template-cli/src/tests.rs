//! Externalized unit tests for `rust-template-cli`.

use crate::cli::{self, CliAction};
use rust_template::OutputMode;

fn to_args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn parse_help_and_version_flags() {
    let help = cli::parse_args(&to_args(&["--help"])).expect("help flag should parse");
    assert_eq!(help, CliAction::Help);

    let version = cli::parse_args(&to_args(&["-V"])).expect("version flag should parse");
    assert_eq!(version, CliAction::Version);
}

#[test]
fn execute_renders_detailed_output_and_handles_double_dash() {
    let args = to_args(&[
        "--mode", "detailed", "--limit", "3", "--prefix", "item", "--", "-literal", "second",
    ]);
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();

    cli::execute(&args, &mut stdout, &mut stderr).expect("CLI execution should succeed");
    assert!(stderr.is_empty(), "stderr should be empty on success");

    let rendered = String::from_utf8(stdout).expect("stdout is valid UTF-8");
    assert_eq!(
        rendered,
        "1. item:-literal\n2. item:second\nprocessed 2 item(s)\n"
    );
}

#[test]
fn parse_args_rejects_invalid_options_and_values() {
    let unknown = cli::parse_args(&to_args(&["--unknown"])).expect_err("unknown flag must fail");
    assert!(
        unknown.contains("unknown option `--unknown`"),
        "unexpected error: {unknown}"
    );

    let bad_mode =
        cli::parse_args(&to_args(&["--mode", "verbose"])).expect_err("invalid mode must fail");
    assert!(
        bad_mode.contains("invalid mode `verbose`"),
        "unexpected error: {bad_mode}"
    );

    let zero_limit =
        cli::parse_args(&to_args(&["--limit", "0"])).expect_err("zero limit must fail");
    assert_eq!(zero_limit, "limit must be greater than zero");

    let missing_val =
        cli::parse_args(&to_args(&["--prefix"])).expect_err("missing flag value must fail");
    assert_eq!(missing_val, "missing value for `--prefix`");

    let default_run = cli::parse_args(&to_args(&["alpha"])).expect("positional arg should parse");
    if let CliAction::Run { config, items } = default_run {
        assert_eq!(config.mode(), OutputMode::Summary);
        assert_eq!(items, ["alpha"]);
    } else {
        panic!("expected CliAction::Run, got {default_run:?}");
    }
}
