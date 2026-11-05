//! Configuration, newtypes, and option builders.

use std::num::NonZeroUsize;

use crate::{Error, Result};

/// Default maximum number of items processed in a single batch.
pub const DEFAULT_LIMIT: usize = 64;

/// Upper bound on the number of items processed in a single batch.
///
/// Uses a newtype (`#newtypes-vs-type-aliases`) instead of a bare `usize` so
/// non-zero invariants are enforced at construction time and the value can be
/// safely used as an ordered map key (`#important-traits`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct Limit(NonZeroUsize);

impl Limit {
    /// Constructs a validated non-zero [`Limit`].
    ///
    /// Named `try_new` because construction is fallible (`#naming-initialization-functions`).
    ///
    /// # Errors
    ///
    /// Returns [`Error::ZeroLimit`] if `value` is `0`.
    pub fn try_new(value: usize) -> Result<Self> {
        NonZeroUsize::new(value).map(Self).ok_or(Error::ZeroLimit)
    }

    /// Constructs a [`Limit`] from a [`NonZeroUsize`].
    ///
    /// Paired with `impl From<NonZeroUsize> for Limit` (`#from-impls`).
    pub const fn from_non_zero(value: NonZeroUsize) -> Self {
        Self(value)
    }

    /// Returns the underlying non-zero item cap as a `usize`.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get()
    }
}

impl Default for Limit {
    fn default() -> Self {
        let fallback = NonZeroUsize::new(DEFAULT_LIMIT).expect("DEFAULT_LIMIT is non-zero");
        Self(fallback)
    }
}

impl From<NonZeroUsize> for Limit {
    fn from(value: NonZeroUsize) -> Self {
        Self::from_non_zero(value)
    }
}

/// Controls how [`crate::Report`] formats processed items.
///
/// Uses a descriptive `enum` instead of a `bool` parameter (`#enum-vs-bool`) and
/// `#[non_exhaustive]` so new output formats can be added without breaking callers
/// (`#non-exhaustive-enums`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum OutputMode {
    /// Emits a single-line summary count.
    #[default]
    Summary,
    /// Emits one numbered line per processed item followed by the summary count.
    Detailed,
}

/// Configuration options for [`crate::Engine`].
///
/// Implements [`Default`] alongside [`Config::new`] (`#options-should-implement-default`)
/// and follows Google Rust Style Guide getter, setter, and builder naming
/// (`#getters-and-setters`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct Config {
    mode: OutputMode,
    limit: Limit,
    prefix: Option<String>,
}

impl Config {
    /// Creates a configuration with [`OutputMode::Summary`], [`DEFAULT_LIMIT`], and no prefix.
    pub fn new() -> Self {
        Self {
            mode: OutputMode::Summary,
            limit: Limit::default(),
            prefix: None,
        }
    }

    /// Builder method setting the [`OutputMode`].
    pub fn output_mode(mut self, mode: OutputMode) -> Self {
        self.mode = mode;
        self
    }

    /// Builder method setting the maximum item [`Limit`].
    pub fn max_items(mut self, limit: Limit) -> Self {
        self.limit = limit;
        self
    }

    /// Builder method setting a label prefix applied to each item.
    ///
    /// Accepts `&str` rather than `&String` (`#flexible-references`).
    pub fn prefix(mut self, prefix: &str) -> Self {
        self.prefix = Some(prefix.to_owned());
        self
    }

    /// Returns the configured [`OutputMode`].
    pub const fn mode(&self) -> OutputMode {
        self.mode
    }

    /// Sets the [`OutputMode`].
    pub fn set_mode(&mut self, mode: OutputMode) {
        self.mode = mode;
    }

    /// Replaces the [`OutputMode`] and returns the previous value.
    pub const fn replace_mode(&mut self, mode: OutputMode) -> OutputMode {
        std::mem::replace(&mut self.mode, mode)
    }

    /// Returns the configured item [`Limit`].
    pub const fn limit(&self) -> Limit {
        self.limit
    }

    /// Sets the item [`Limit`].
    pub fn set_limit(&mut self, limit: Limit) {
        self.limit = limit;
    }

    /// Returns the optional prefix as a borrowed `&str` (`#flexible-references`).
    #[must_use]
    pub fn prefix_str(&self) -> Option<&str> {
        self.prefix.as_deref()
    }

    /// Clears the configured prefix and returns the previous value (`#getters-and-setters`).
    #[must_use]
    pub fn take_prefix(&mut self) -> Option<String> {
        self.prefix.take()
    }

    /// Calls `f` with the optional prefix slice (`#closure-accessors`).
    pub fn with_prefix<R>(&self, f: impl FnOnce(Option<&str>) -> R) -> R {
        f(self.prefix.as_deref())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}
