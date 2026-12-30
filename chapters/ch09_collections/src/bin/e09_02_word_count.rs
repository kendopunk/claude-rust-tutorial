//! # 9.2: Counting with the entry API
//!
//! **Implement: replace each `todo!()`**
//!
//! Count words case-insensitively. A word is a run of alphabetic characters or apostrophes.
//!
//! ## Hints
//!
//! 1. `str::split` accepts a closure that identifies separators. What does it give for two
//!    adjacent ones?
//! 2. `entry` finds or creates a slot in a single lookup.
//!
//! Check: `cargo ex 9 2`   Run `main`: `cargo ex run 9 2`

use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, usize> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let c = word_count("The cat -- the CAT! -- isn't the dog.");
        assert_eq!(c.len(), 4);
        assert_eq!((c["the"], c["cat"], c["isn't"], c["dog"]), (3, 2, 1, 1));
    }
}
