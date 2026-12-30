//! # Answer 2.13: Parsing number literals
//!
//! ## Why
//!
//! Choose the (digits, radix) pair first and parse in one place. `from_str_radix` handles
//! validation and overflow, and `.ok()` drops the error detail we don't need.

fn parse_literal(s: &str) -> Option<u32> {
    let (digits, radix) = if let Some(rest) = s.strip_prefix("0x") {
        (rest, 16)
    } else if let Some(rest) = s.strip_prefix("0o") {
        (rest, 8)
    } else if let Some(rest) = s.strip_prefix("0b") {
        (rest, 2)
    } else {
        (s, 10)
    };
    u32::from_str_radix(&digits.replace('_', ""), radix).ok()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid() {
        assert_eq!(parse_literal("1_000_000"), Some(1_000_000));
        assert_eq!(parse_literal("0xFF"), Some(255));
        assert_eq!(parse_literal("0b1010_0001"), Some(161));
        assert_eq!(parse_literal("0o17"), Some(15));
    }
    #[test]
    fn invalid() {
        for s in ["", "0x", "0b2", "12a", "99999999999"] {
            assert_eq!(parse_literal(s), None, "input {s:?}");
        }
    }
}
