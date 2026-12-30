//! # 17.5: Cleaning up numbers
//!
//! **Implement: replace each `todo!()`**
//!
//! Convert price texts into cents. Accept an optional currency symbol before or after, spaces,
//! and the formats `1,234.50`, `1.234,50`, `99` and `5.5`. The rule: the last `.` or `,` is the
//! decimal separator if one or two digits follow it; all other separators are ignored.
//!
//! ## Hints
//!
//! 1. Keep only the digits and separators first.
//! 2. `rfind` accepts an array of characters.
//!
//! Check: `cargo ex 17 5`   Run `main`: `cargo ex run 17 5`

fn parse_cents(text: &str) -> Option<u64> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        for (text, cents) in [
            ("$1,234.50", 123_450),
            ("1.234,50 €", 123_450),
            ("99", 9_900),
            ("£ 5.5", 550),
            ("1,234", 123_400),
            ("1.000.000", 100_000_000),
            ("USD 0.05", 5),
        ] {
            assert_eq!(parse_cents(text), Some(cents), "input {text:?}");
        }
    }
    #[test]
    fn rejects() {
        assert_eq!(parse_cents("call us"), None);
        assert_eq!(parse_cents(""), None);
    }
}
