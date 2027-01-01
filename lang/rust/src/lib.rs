//! When to run. `itsu` (いつ, Japanese for "when") answers three questions and does nothing else:
//!
//! - is a schedule due now, and when is it next ([`When`]);
//! - may a rate-limited caller go now, and when is the next time it may ([`Pace`]), also after the calls
//!   and the limits it has had ([`Used`]);
//! - does an error message say that a limit was reached ([`limited`]).
//!
//! It has no clock, no threads and no storage: the caller passes the time in, keeps when it last ran, and starts the
//! work itself. Times are seconds since the Unix epoch. The rules are in the repository's `spec/`, and every
//! implementation passes the examples in `conformance/`.
//!
//! ```
//! use itsu::When;
//!
//! let nightly = When { cron: Some("0 4 * * *".into()), timezone: Some("UTC".into()), ..When::default() };
//! nightly.check().unwrap();
//! let four = 1_797_220_800.0; // 2026-12-14 04:00 UTC
//! assert!(nightly.due(None, four));
//! assert!(!nightly.due(Some(four), four + 60.0)); // once in that hour
//! assert_eq!(nightly.next(Some(four), four + 60.0), Some(four + 86_400.0));
//! ```

mod clock;
mod cron;
mod pace;
mod used;
mod when;

pub use pace::{DEFAULT_LIMIT_REST_MINUTES, Pace, limited};
pub use used::{DEFAULT_LIMIT_REST_MAX_MINUTES, Used};
pub use when::When;

/// What is wrong with a schedule or a pace, in words for the person who wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(String);

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Error(message.into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}
