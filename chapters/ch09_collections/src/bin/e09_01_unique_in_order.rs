//! # 9.1: Removing duplicates, keeping order
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the distinct values in order of first appearance, in O(n).
//!
//! ## Hints
//!
//! 1. `Vec::dedup` only handles neighbors. What gives you fast "have I seen this?" checks?
//! 2. `HashSet::insert` returns something useful.
//!
//! Check: `cargo ex 9 1`   Run `main`: `cargo ex run 9 1`

use std::collections::HashSet;

fn unique(values: &[i32]) -> Vec<i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_order() {
        assert_eq!(unique(&[3, 1, 3, 2, 1]), [3, 1, 2]);
        assert!(unique(&[]).is_empty());
    }
}
