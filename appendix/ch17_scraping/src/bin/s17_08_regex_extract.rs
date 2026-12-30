//! # Answer 17.8: Regular expressions on text
//!
//! ## Why
//!
//! Regexes are fine for patterns within *text*, but not for parsing HTML structure. Compiling
//! is expensive compared to matching, so keep the `Regex` in a `LazyLock`. Range checks are
//! clearer in Rust than in the pattern.

use regex::Regex;
use std::sync::LazyLock;

fn dates(text: &str) -> Vec<(u16, u8, u8)> {
    static DATE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?<year>\d{4})-(?<month>\d{2})-(?<day>\d{2})\b").expect("valid regex")
    });
    DATE.captures_iter(text)
        .filter_map(|c| {
            let date = (
                c["year"].parse().ok()?,
                c["month"].parse().ok()?,
                c["day"].parse().ok()?,
            );
            ((1..=12).contains(&date.1) && (1..=31).contains(&date.2)).then_some(date)
        })
        .collect()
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
