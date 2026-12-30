//! # 9.3: Grouping by a key
//!
//! **Implement: replace each `todo!()`**
//!
//! Group words that are anagrams of each other. Sort the words in each group, and sort the
//! groups by their first word.
//!
//! ## Hints
//!
//! 1. What do all anagrams of a word have in common that could serve as a map key?
//! 2. `or_default` works for any value type that implements `Default`.
//!
//! Check: `cargo ex 9 3`   Run `main`: `cargo ex run 9 3`

use std::collections::HashMap;

fn group_anagrams<'a>(words: &[&'a str]) -> Vec<Vec<&'a str>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups() {
        assert_eq!(
            group_anagrams(&["tea", "tan", "eat", "bat", "ate", "nat"]),
            vec![vec!["ate", "eat", "tea"], vec!["bat"], vec!["nat", "tan"]]
        );
    }
}
