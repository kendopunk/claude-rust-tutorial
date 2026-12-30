//! # 1.5: Early exits with let-else
//!
//! **Implement: replace each `todo!()`**
//!
//! Parse a `"WIDTHxHEIGHT"` string such as `"640x480"` into a tuple. Return `None` for anything
//! malformed. Aim for a flat function: no nested `if let` or `match`.
//!
//! ## Hints
//!
//! 1. `str::split_once` gives you an `Option` of a pair.
//! 2. `let PATTERN = expr else { ... };` requires the `else` block to diverge.
//!
//! Check: `cargo ex 1 5`   Run `main`: `cargo ex run 1 5`

fn parse_size(s: &str) -> Option<(u32, u32)> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good() {
        assert_eq!(parse_size("640x480"), Some((640, 480)));
    }
    #[test]
    fn bad() {
        for s in ["", "640", "x", "640x", "ax4", "1x2x3", "-1x5"] {
            assert_eq!(parse_size(s), None, "input {s:?}");
        }
    }
}
