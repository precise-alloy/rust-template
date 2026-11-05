//! Binary entrypoint for `rust-template-cli`.
//!
//! Non-leaf root module (`#non-leaf-modules`): delegates immediately to `cli`.

mod cli;

#[cfg(test)]
mod tests;

fn main() -> std::process::ExitCode {
    cli::run_cli()
}
