//! Reference library crate demonstrating the Google Rust Style Guide and
//! workspace hygiene conventions.
//!
//! This root module is a non-leaf module (`#non-leaf-modules`): it contains only
//! crate-level documentation, module declarations, and public re-exports. All
//! implementation logic resides in flat leaf modules under `src/`.
//!
//! # Examples
//!
//! ```
//! use rust_template::{Config, Engine, Limit, OutputMode};
//!
//! let config = Config::new()
//!     .output_mode(OutputMode::Detailed)
//!     .max_items(Limit::try_new(4).expect("non-zero limit"))
//!     .prefix("item");
//! let engine = Engine::new(config);
//! let report = engine.process(["alpha", "beta"]).expect("valid records");
//! assert_eq!(report.len(), 2);
//! ```

#![warn(missing_docs)]

mod config;
mod engine;
mod error;

#[cfg(test)]
mod tests;

pub use config::{Config, DEFAULT_LIMIT, Limit, OutputMode};
pub use engine::{Engine, Report};
pub use error::{Error, Result};
