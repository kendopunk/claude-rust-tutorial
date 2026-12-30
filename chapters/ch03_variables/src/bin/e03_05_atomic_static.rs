//! # 3.5: A global counter
//!
//! **Implement: replace each `todo!()`**
//!
//! `next_id` returns 1, 2, 3, ... across the whole program, with no `unsafe` and no `static
//! mut`. `NEXT` is already declared, and it isn't `mut`.
//!
//! ## Hints
//!
//! 1. Which atomic method adds and tells you the old value in a single step?
//! 2. For a plain counter, `Ordering::Relaxed` is sufficient.
//!
//! Check: `cargo ex 3 5`   Run `main`: `cargo ex run 3 5`

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_across_threads() {
        let handles: Vec<_> = (0..4)
            .map(|_| std::thread::spawn(|| (0..500).map(|_| next_id()).collect::<Vec<_>>()))
            .collect();
        let mut ids: Vec<u64> = handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect();
        ids.sort();
        assert_eq!(ids, (1..=2000).collect::<Vec<u64>>());
    }
}
