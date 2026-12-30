//! # 9.9: The k largest with a heap
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the `k` largest values in descending order, keeping at most `k + 1` values in memory
//! at a time.
//!
//! ## Hints
//!
//! 1. `BinaryHeap` is a max-heap. To evict the *smallest* of your candidates you need a
//!    min-heap.
//! 2. `std::cmp::Reverse` flips an ordering.
//!
//! Check: `cargo ex 9 9`   Run `main`: `cargo ex run 9 9`

use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn top_k(values: impl Iterator<Item = u32>, k: usize) -> Vec<u32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_top() {
        assert_eq!(top_k([5, 1, 9, 3, 9, 7].into_iter(), 3), [9, 9, 7]);
        assert_eq!(top_k([1, 2].into_iter(), 5), [2, 1]);
        assert!(top_k([1, 2].into_iter(), 0).is_empty());
        assert_eq!(top_k(0..1_000_000, 2), [999_999, 999_998]);
    }
}
