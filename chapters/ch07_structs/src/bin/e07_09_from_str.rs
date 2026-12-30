//! # 7.9: Implementing FromStr
//!
//! **Implement: replace each `todo!()`**
//!
//! Make `"#ff8000".parse::<Rgb>()` work. Require the `#` and exactly six hex digits.
//!
//! ## Hints
//!
//! 1. `u8::from_str_radix` parses a two-digit piece. Careful: it also accepts a leading `+`.
//! 2. Slicing a `&str` with multi-byte characters may panic, so validate first.
//!
//! Check: `cargo ex 7 9`   Run `main`: `cargo ex run 7 9`

use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Rgb(u8, u8, u8);

#[derive(Debug, PartialEq)]
struct ParseRgbError;

impl FromStr for Rgb {
    type Err = ParseRgbError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!("#ff8000".parse(), Ok(Rgb(255, 128, 0)));
        assert_eq!("#0A0b0C".parse(), Ok(Rgb(10, 11, 12)));
    }
    #[test]
    fn rejects() {
        for bad in [
            "", "ff8000", "#ff80", "#ff80000", "#gg0000", "#+1+1+1", "#ééé",
        ] {
            assert_eq!(bad.parse::<Rgb>(), Err(ParseRgbError), "input {bad:?}");
        }
    }
}
