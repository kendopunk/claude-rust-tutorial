//! # 7.8: Implementing Display
//!
//! **Implement: replace each `todo!()`**
//!
//! Format money such as `$1,234.05` or `-$0.50`. Also honor width and alignment, so
//! `format!("{:>10}", money)` right-aligns the result.
//!
//! ## Hints
//!
//! 1. `{:02}` pads with zeros. `unsigned_abs` avoids trouble with the sign.
//! 2. For width and alignment, build the text first and hand it to a `Formatter` method that
//!    pads.
//!
//! Check: `cargo ex 7 8`   Run `main`: `cargo ex run 7 8`

use std::fmt;

struct Money {
    cents: i64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
