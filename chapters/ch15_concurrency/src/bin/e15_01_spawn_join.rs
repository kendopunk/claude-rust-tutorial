//! # 15.1: Spawning and collecting results
//!
//! **Implement: replace each `todo!()`**
//!
//! Compute the sum of each vector on its own thread and return the sums in the original order.
//!
//! ## Hints
//!
//! 1. `thread::spawn` returns a handle, and `join` returns the closure's result.
//! 2. If you spawn and join within a single lazy iterator chain, do the threads really overlap?
//!
//! Check: `cargo ex 15 1`   Run `main`: `cargo ex run 15 1`

use std::thread;

fn sums(lists: Vec<Vec<u64>>) -> Vec<u64> {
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
        assert_eq!(
            sums(vec![vec![1, 2], vec![], (1..=1000).collect()]),
            [3, 0, 500500]
        );
    }
}
