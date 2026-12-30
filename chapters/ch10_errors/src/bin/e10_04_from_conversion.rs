//! # 10.4: Letting ? convert errors
//!
//! **Fix it: this file does not compile yet**
//!
//! `parse_ratio` produces two different error types. Make `?` work by adding what's missing.
//! Don't change `parse_ratio`, and don't use `Box<dyn Error>`.
//!
//! ## Hints
//!
//! 1. `?` calls a conversion trait on the error. Which one?
//! 2. You need one impl per source error type.
//!
//! Check: `cargo ex 10 4`   Run `main`: `cargo ex run 10 4`

use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug, PartialEq)]
enum RatioError {
    Format,
    Int(ParseIntError),
    Float(ParseFloatError),
}

/// Parses e.g. "3*0.5": an integer times a float.
fn parse_ratio(text: &str) -> Result<f64, RatioError> {
    let (count, factor) = text.split_once('*').ok_or(RatioError::Format)?;
    let count: i32 = count.parse()?;
    let factor: f64 = factor.parse()?;
    Ok(f64::from(count) * factor)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_ratio("3*0.5"), Ok(1.5));
    }
    #[test]
    fn keeps_the_cause() {
        assert_eq!(parse_ratio("3"), Err(RatioError::Format));
        assert!(matches!(parse_ratio("x*1"), Err(RatioError::Int(_))));
        assert!(matches!(parse_ratio("1*x"), Err(RatioError::Float(_))));
    }
}
