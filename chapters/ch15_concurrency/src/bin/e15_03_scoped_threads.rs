//! # 15.3: Borrowing with scoped threads
//!
//! **Implement: replace each `todo!()`**
//!
//! Double every value in place using `threads` threads, each working on its own part of the
//! slice. Don't use `Arc`, `Mutex` or cloning.
//!
//! ## Hints
//!
//! 1. `thread::scope` guarantees that all its threads finish before it returns.
//! 2. Which slice method splits into non-overlapping mutable pieces? Avoid a chunk size of 0.
//!
//! Check: `cargo ex 15 3`   Run `main`: `cargo ex run 15 3`

use std::thread;

/// Assume `threads > 0`.
fn double_all(values: &mut [i32], threads: usize) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        let mut v: Vec<i32> = (0..10).collect();
        double_all(&mut v, 3);
        assert_eq!(v, (0..10).map(|x| x * 2).collect::<Vec<_>>());
        double_all(&mut v[..1], 8);
        double_all(&mut [], 4);
    }
}
