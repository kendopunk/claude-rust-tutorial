//! # 17.8: Regular expressions on text
//!
//! **Implement: replace each `todo!()`**
//!
//! Find all the dates of the form `YYYY-MM-DD` in the text and return them as `(year, month,
//! day)`, ignoring months outside 1-12 and days outside 1-31. Compile the regex only once per
//! program.
//!
//! ## Hints
//!
//! 1. Named groups, `(?<year>\d{4})`, make the captures readable.
//! 2. `\b` prevents matches within longer digit sequences.
//! 3. `LazyLock` from chapter 3 fits here.
//!
//! Check: `cargo ex 17 8`   Run `main`: `cargo ex run 17 8`

use regex::Regex;
use std::sync::LazyLock;

fn dates(text: &str) -> Vec<(u16, u8, u8)> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_dates() {
        let text = "From 2024-01-31 to 2024-02-05; not 2024-13-01, 2024-01-32 or 12024-01-011.";
        assert_eq!(dates(text), [(2024, 1, 31), (2024, 2, 5)]);
    }
}
