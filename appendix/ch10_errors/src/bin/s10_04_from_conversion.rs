//! # Answer 10.4: Letting ? convert errors
//!
//! ## Why
//!
//! `?` applies `From::from` to the error. With a `From` impl for each source type the
//! conversions become invisible. `#[from]` in `thiserror` writes the same impls.

use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug, PartialEq)]
enum RatioError {
    Format,
    Int(ParseIntError),
    Float(ParseFloatError),
}

impl From<ParseIntError> for RatioError {
    fn from(e: ParseIntError) -> Self {
        RatioError::Int(e)
    }
}

impl From<ParseFloatError> for RatioError {
    fn from(e: ParseFloatError) -> Self {
        RatioError::Float(e)
    }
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
