//! # 6.8: Merging sorted slices
//!
//! **Implement: replace each `todo!()`**
//!
//! Merge two sorted slices into one sorted vector in O(n + m), without calling `sort`.
//!
//! ## Hints
//!
//! 1. Shrink the slices from the front as you go: `(a, b)` can be reassigned as a pair.
//! 2. Match on both slices at once with slice patterns.
//!
//! Check: `cargo ex 6 8`   Run `main`: `cargo ex run 6 8`

fn merge(mut a: &[i32], mut b: &[i32]) -> Vec<i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges() {
        assert_eq!(merge(&[1, 4, 6], &[2, 3, 5, 9]), [1, 2, 3, 4, 5, 6, 9]);
        assert_eq!(merge(&[], &[1]), [1]);
        assert_eq!(merge(&[1, 1], &[1]), [1, 1, 1]);
        assert!(merge(&[], &[]).is_empty());
    }
}
