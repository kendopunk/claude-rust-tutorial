//! # Answer 17.5: Cleaning up numbers
//!
//! ## Why
//!
//! Normalize, then split at the decimal separator, if there is one. Working in integer cents
//! avoids float rounding. The rule is a heuristic, so when a site states its locale, use that
//! instead.

fn parse_cents(text: &str) -> Option<u64> {
    let cleaned: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
        .collect();
    let (whole, fraction) = match cleaned.rfind(['.', ',']) {
        Some(i) if matches!(cleaned.len() - i - 1, 1 | 2) => (&cleaned[..i], &cleaned[i + 1..]),
        _ => (cleaned.as_str(), ""),
    };
    let whole: String = whole.chars().filter(char::is_ascii_digit).collect();
    let whole: u64 = whole.parse().ok()?;
    let fraction: u64 = format!("{fraction:0<2}").parse().ok()?;
    whole.checked_mul(100)?.checked_add(fraction)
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
