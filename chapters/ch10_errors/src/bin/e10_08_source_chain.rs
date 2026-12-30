//! # 10.8: Walking the chain of causes
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement `source` for `ConfigError`, then write `report`, which joins an error and all its
//! causes with `" <- "`.
//!
//! ## Hints
//!
//! 1. `source` returns `Option<&(dyn Error + 'static)>`. A reference to the inner error coerces
//!    to that.
//! 2. Loop with a "current error" variable until `source()` gives `None`.
//!
//! Check: `cargo ex 10 8`   Run `main`: `cargo ex run 10 8`

use std::{error::Error, fmt, num::ParseIntError};

#[derive(Debug)]
struct ConfigError {
    key: String,
    cause: ParseIntError,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad value for {}", self.key)
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!()
    }
}

fn report(error: &dyn Error) -> String {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_causes() {
        let cause = "x".parse::<i32>().unwrap_err();
        assert_eq!(report(&cause), "invalid digit found in string");
        let e = ConfigError {
            key: "port".into(),
            cause,
        };
        assert_eq!(
            report(&e),
            "bad value for port <- invalid digit found in string"
        );
    }
}
