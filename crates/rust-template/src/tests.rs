//! Externalized unit tests for `rust-template`.

use std::num::NonZeroUsize;

use crate::{Config, Engine, Error, Limit, OutputMode};

#[test]
fn limit_rejects_zero_and_accepts_positive_values() {
    let err = Limit::try_new(0).expect_err("zero limit must be rejected");
    assert_eq!(
        err,
        Error::ZeroLimit,
        "Limit::try_new(0) must return Error::ZeroLimit"
    );
    assert_eq!(err.to_string(), "limit must be greater than zero");

    let non_zero = NonZeroUsize::new(8).expect("8 is non-zero");
    let limit = Limit::from(non_zero);
    assert_eq!(limit.get(), 8);
    assert_eq!(Limit::default().get(), 64);
}

#[test]
fn config_accessors_and_builders_preserve_invariants() {
    let limit = Limit::try_new(4).expect("4 is non-zero");
    let mut config = Config::default()
        .output_mode(OutputMode::Detailed)
        .max_items(limit)
        .prefix("tag");

    assert_eq!(config.mode(), OutputMode::Detailed);
    assert_eq!(config.limit(), limit);
    assert_eq!(config.prefix_str(), Some("tag"));

    let prefix_len = config.with_prefix(|prefix| prefix.map_or(0, str::len));
    assert_eq!(prefix_len, 3);

    let previous_mode = config.replace_mode(OutputMode::Summary);
    assert_eq!(previous_mode, OutputMode::Detailed);
    assert_eq!(config.mode(), OutputMode::Summary);

    config.set_mode(OutputMode::Detailed);
    config.set_limit(Limit::default());
    assert_eq!(config.take_prefix().as_deref(), Some("tag"));
    assert_eq!(config.prefix_str(), None);
}

#[test]
fn engine_processes_items_and_renders_summary_and_detailed_modes() {
    let summary_engine = Engine::default();
    assert_eq!(summary_engine.config().mode(), OutputMode::Summary);

    let empty_report = summary_engine
        .process(std::iter::empty::<&str>())
        .expect("empty input is valid");
    assert!(empty_report.is_empty());
    assert_eq!(empty_report.len(), 0);
    assert_eq!(empty_report.render(), "processed 0 item(s)");

    let detailed_config = Config::new()
        .output_mode(OutputMode::Detailed)
        .prefix("pkg");
    let engine = Engine::new(detailed_config);
    let report = engine
        .process(["  alpha ", "beta"])
        .expect("two non-empty items within default limit");

    assert!(!report.is_empty());
    assert_eq!(report.len(), 2);
    assert_eq!(report.mode(), OutputMode::Detailed);

    let collected: Vec<&str> = report.items().collect();
    assert_eq!(collected, ["pkg:alpha", "pkg:beta"]);
    assert_eq!(
        report.render(),
        "1. pkg:alpha\n2. pkg:beta\nprocessed 2 item(s)"
    );
}

#[test]
fn engine_reports_empty_input_and_limit_exceeded_errors() {
    let limit = Limit::try_new(2).expect("2 is non-zero");
    let engine = Engine::new(Config::new().max_items(limit));

    let empty_err = engine
        .process(["valid", "   "])
        .expect_err("whitespace-only item must fail");
    assert_eq!(empty_err, Error::EmptyInput { index: 1 });
    assert_eq!(
        empty_err.to_string(),
        "input item at index 1 must not be empty"
    );

    let limit_err = engine
        .process(["one", "two", "three"])
        .expect_err("third item must exceed limit of 2");
    assert_eq!(
        limit_err,
        Error::LimitExceeded {
            limit: 2,
            actual: 3
        }
    );
    assert_eq!(
        limit_err.to_string(),
        "input count 3 exceeds configured limit 2"
    );
}
