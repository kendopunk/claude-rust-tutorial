//! # Answer 7.8: Implementing Display
//!
//! ## Why
//!
//! Implementing `Display` gives you `to_string()` too. `write!(f, ...)` ignores the caller's
//! width, while `f.pad(&text)` applies width, alignment and fill.

use std::fmt;

struct Money {
    cents: i64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs();
        let digits = (abs / 100).to_string();
        let mut grouped = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(c);
        }
        f.pad(&format!("{sign}${grouped}.{:02}", abs % 100))
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        for (cents, text) in [
            (5, "$0.05"),
            (-50, "-$0.50"),
            (123_405, "$1,234.05"),
            (100_000_000, "$1,000,000.00"),
        ] {
            assert_eq!(Money { cents }.to_string(), text);
        }
    }
    #[test]
    fn pads() {
        assert_eq!(format!("[{:>8}]", Money { cents: 150 }), "[   $1.50]");
    }
}
