//! Core processing engine and report output.

use crate::{Config, Error, OutputMode, Result};

/// Immutable processing engine that validates and normalizes input records.
///
/// `Engine` owns its [`Config`] directly without `Rc` or `Arc` (`#avoid-rc-arc`)
/// and is `Send + Sync` so callers can share a single `&Engine` across threads.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[must_use]
pub struct Engine {
    config: Config,
}

impl Engine {
    /// Creates an [`Engine`] with the provided [`Config`].
    pub const fn new(config: Config) -> Self {
        Self { config }
    }

    /// Borrows the engine's [`Config`].
    #[must_use]
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// Validates and normalizes an iterator of string-like items into a [`Report`].
    ///
    /// Accepts `impl IntoIterator` (`#accept-iterators`) over any `AsRef<str>`
    /// (`#flexible-references`) so callers can pass slices, arrays, or adapter
    /// chains without pre-allocating a `Vec`.
    ///
    /// # Errors
    ///
    /// - Returns [`Error::EmptyInput`] if any item is empty after trimming whitespace.
    /// - Returns [`Error::LimitExceeded`] if more items are supplied than [`Config::limit`].
    pub fn process<I, S>(&self, inputs: I) -> Result<Report>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let max_items = self.config.limit().get();
        let mut items: Vec<String> = Vec::new();

        for (index, raw) in inputs.into_iter().enumerate() {
            let actual = index + 1;
            if actual > max_items {
                return Err(Error::LimitExceeded {
                    limit: max_items,
                    actual,
                });
            }
            let trimmed = raw.as_ref().trim();
            if trimmed.is_empty() {
                return Err(Error::EmptyInput { index });
            }
            let formatted = match self.config.prefix_str() {
                Some(prefix) => format!("{prefix}:{trimmed}"),
                None => trimmed.to_owned(),
            };
            items.push(formatted);
        }

        Ok(Report {
            items,
            mode: self.config.mode(),
        })
    }
}

/// Validated output produced by [`Engine::process`].
///
/// Provides both [`Report::len`] and [`Report::is_empty`] (`#expected-api-sets`)
/// and exposes processed items via an iterator (`#return-iterators`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct Report {
    items: Vec<String>,
    mode: OutputMode,
}

impl Report {
    /// Returns the number of processed items in the report.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` when the report contains zero items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the [`OutputMode`] used when rendering this report.
    pub const fn mode(&self) -> OutputMode {
        self.mode
    }

    /// Returns an iterator over the processed item strings (`#return-iterators`).
    pub fn items(&self) -> impl Iterator<Item = &str> {
        self.items.iter().map(String::as_str)
    }

    /// Renders the report into a human-readable string according to [`Report::mode`].
    #[must_use]
    pub fn render(&self) -> String {
        // Import `fmt::Write` locally within the function that uses it (#prefer-local-trait-imports).
        use std::fmt::Write;

        assert!(
            self.items.iter().all(|item| !item.is_empty()),
            "`Report` is constructed by `Engine::process`, which rejects empty items"
        );

        match self.mode {
            OutputMode::Summary => format!("processed {} item(s)", self.items.len()),
            OutputMode::Detailed => {
                let mut out = String::new();
                for (index, item) in self.items.iter().enumerate() {
                    let number = index + 1;
                    writeln!(out, "{number}. {item}")
                        .expect("writing to an in-memory String cannot fail");
                }
                write!(out, "processed {} item(s)", self.items.len())
                    .expect("writing to an in-memory String cannot fail");
                out
            }
        }
    }
}
