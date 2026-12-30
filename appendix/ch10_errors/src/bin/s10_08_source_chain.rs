//! # Answer 10.8: Walking the chain of causes
//!
//! ## Why
//!
//! An error should *either* include its cause in its `Display` or expose it as `source`, not
//! both, so that reports don't repeat themselves. `std::iter::successors` is an elegant
//! alternative to the loop.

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
        Some(&self.cause)
    }
}

fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        text += &format!(" <- {cause}");
        current = cause.source();
    }
    text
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
