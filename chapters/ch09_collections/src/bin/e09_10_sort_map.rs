//! # 9.10: Sorting a map by value
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the `n` highest scorers as `(name, score)`, highest first, with ties broken
//! alphabetically.
//!
//! ## Hints
//!
//! 1. Maps can't be sorted; collect their entries first.
//! 2. Compare tuples of keys, reversing just one part.
//!
//! Check: `cargo ex 9 10`   Run `main`: `cargo ex run 9 10`

use std::cmp::Reverse;
use std::collections::HashMap;

fn leaders(scores: &HashMap<String, u32>, n: usize) -> Vec<(&str, u32)> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks() {
        let s: HashMap<String, u32> = [("bo", 5), ("al", 5), ("cy", 9), ("di", 1)]
            .map(|(k, v)| (k.to_string(), v))
            .into();
        assert_eq!(leaders(&s, 3), [("cy", 9), ("al", 5), ("bo", 5)]);
        assert_eq!(leaders(&s, 10).len(), 4);
    }
}
