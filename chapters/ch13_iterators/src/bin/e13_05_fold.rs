//! # 13.5: Run-length encoding with fold
//!
//! **Implement: replace each `todo!()`**
//!
//! Encode consecutive equal characters as `(char, count)` pairs, using `fold` with a `Vec` as
//! the accumulator.
//!
//! ## Hints
//!
//! 1. Each step either extends the last run or starts a new one.
//! 2. `last_mut` gives you access to the run in progress.
//!
//! Check: `cargo ex 13 5`   Run `main`: `cargo ex run 13 5`

fn encode(text: &str) -> Vec<(char, usize)> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes() {
        assert_eq!(encode("aaabcc"), [('a', 3), ('b', 1), ('c', 2)]);
        assert_eq!(encode("aba"), [('a', 1), ('b', 1), ('a', 1)]);
        assert!(encode("").is_empty());
    }
}
