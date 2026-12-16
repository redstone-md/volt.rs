use std::fmt::Display;
use std::time::{SystemTime, UNIX_EPOCH};

use voltrs::{Error, Result, log};

/// Turns infrastructure errors (database, cache, mail, HTTP) into a logged 500 that hides the details from users.
pub trait ResultExt<T> {
    fn or_internal(self, what: &str) -> Result<T>;
}

impl<T, E: Display> ResultExt<T> for std::result::Result<T, E> {
    fn or_internal(self, what: &str) -> Result<T> {
        self.map_err(|error| {
            log::error(&format!("{what}: {error}"));
            Error::internal(what.to_owned())
        })
    }
}

/// Unix time in seconds; stored as an integer so every database compares it the same way.
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or_default()
}
