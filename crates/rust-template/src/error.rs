//! Error and result types for `rust-template`.

use std::fmt;

/// Convenience result alias using [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Recoverable failure conditions returned by configuration and engine APIs.
///
/// Follows the Google Rust Style Guide (`#important-traits`, `#non-exhaustive-enums`,
/// `#must-use-on-types`) by implementing [`Copy`] and marking the enum
/// `#[non_exhaustive]` and `#[must_use]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum Error {
    /// A configured [`crate::Limit`] was zero.
    ZeroLimit,
    /// An input item was empty or contained only whitespace at the given index.
    EmptyInput {
        /// Zero-based index of the rejected record.
        index: usize,
    },
    /// The input stream exceeded the configured item [`crate::Limit`].
    LimitExceeded {
        /// Maximum number of items permitted by the active configuration.
        limit: usize,
        /// Actual number of items encountered when the limit was exceeded.
        actual: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroLimit => f.write_str("limit must be greater than zero"),
            Self::EmptyInput { index } => {
                write!(f, "input item at index {index} must not be empty")
            }
            Self::LimitExceeded { limit, actual } => {
                write!(f, "input count {actual} exceeds configured limit {limit}")
            }
        }
    }
}

impl std::error::Error for Error {}
