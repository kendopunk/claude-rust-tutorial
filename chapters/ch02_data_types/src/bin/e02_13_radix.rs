//! # 2.13: Parsing number literals
//!
//! **Implement: replace each `todo!()`**
//!
//! Parse integers the way Rust source spells them: optional `0x`, `0o` or `0b` prefix, and
//! underscores anywhere among the digits. Return `None` on failure.
//!
//! ## Hints
//!
//! 1. `str::strip_prefix` returns an `Option<&str>`, which is handy in an `if let` chain.
//! 2. The integer types have an associated function that takes a radix.
//!
//! Check: `cargo ex 2 13`   Run `main`: `cargo ex run 2 13`

fn parse_literal(s: &str) -> Option<u32> {
    todo!()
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
