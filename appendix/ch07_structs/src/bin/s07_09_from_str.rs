//! # Answer 7.9: Implementing FromStr
//!
//! ## Why
//!
//! `str::parse::<T>` works for any `T: FromStr`. Checking that all six bytes are ASCII hex
//! digits first rules out both the `+1` oddity and panics from slicing inside a character.

use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Rgb(u8, u8, u8);

#[derive(Debug, PartialEq)]
struct ParseRgbError;

impl FromStr for Rgb {
    type Err = ParseRgbError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex = s.strip_prefix('#').ok_or(ParseRgbError)?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ParseRgbError);
        }
        let channel =
            |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).map_err(|_| ParseRgbError);
        Ok(Rgb(channel(0)?, channel(2)?, channel(4)?))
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
