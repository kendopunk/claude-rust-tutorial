//! # Answer 3.5: A global counter
//!
//! ## Why
//!
//! A `static` has one address for the whole program, so mutation needs a type that is safe to
//! share. `fetch_add` is one indivisible read-modify-write; a separate `load` and `store` could
//! hand two threads the same id.

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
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
