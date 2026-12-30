//! # 13.6: Flattening
//!
//! **Implement: replace each `todo!()`**
//!
//! `pairs(n)` lists all `(a, b)` with `1 <= a < b <= n` in order. `parse_valid` returns all the
//! valid numbers in lines of space-separated text, skipping junk.
//!
//! ## Hints
//!
//! 1. `flat_map` is `map` followed by `flatten`.
//! 2. `Result` and `Option` can be iterated over, too: they contain zero or one item.
//!
//! Check: `cargo ex 13 6`   Run `main`: `cargo ex run 13 6`

fn pairs(n: u32) -> Vec<(u32, u32)> {
    todo!()
}

fn parse_valid(text: &str) -> Vec<i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_pairs() {
        assert_eq!(pairs(3), [(1, 2), (1, 3), (2, 3)]);
        assert!(pairs(1).is_empty());
    }
    #[test]
    fn parses() {
        assert_eq!(parse_valid("1 x 2\n\n3 4y -5"), [1, 2, 3, -5]);
    }
}
