//! # Answer 9.9: The k largest with a heap
//!
//! ## Why
//!
//! A min-heap of size k holds the best so far, with the weakest on top ready to be evicted: O(n
//! log k). `into_sorted_vec` on `Reverse` items is ascending by `Reverse`, i.e. descending by
//! value.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn top_k(values: impl Iterator<Item = u32>, k: usize) -> Vec<u32> {
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for value in values {
        heap.push(Reverse(value));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_sorted_vec()
        .into_iter()
        .map(|Reverse(v)| v)
        .collect()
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
