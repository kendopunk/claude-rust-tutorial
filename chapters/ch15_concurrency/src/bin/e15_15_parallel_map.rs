//! # 15.15: A parallel map that keeps order
//!
//! **Implement: replace each `todo!()`**
//!
//! Apply `f` to all the items using up to `threads` threads, and return results in input order.
//! Threads should pick up work dynamically, so that one slow item doesn't hold up a whole
//! chunk.
//!
//! ## Hints
//!
//! 1. A shared atomic index can hand out the next piece of work.
//! 2. Send `(index, result)` pairs, and restore the order at the end.
//!
//! Check: `cargo ex 15 15`   Run `main`: `cargo ex run 15 15`

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// Assume `threads > 0`.
fn parallel_map<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration;
    #[test]
    fn keeps_order() {
        let items: Vec<u64> = (0..40).collect();
        let out = parallel_map(&items, 4, |&x| {
            thread::sleep(Duration::from_millis(x % 3));
            x * 2
        });
        assert_eq!(out, (0..40).map(|x| x * 2).collect::<Vec<_>>());
        assert!(parallel_map(&[] as &[i32], 4, |x| *x).is_empty());
    }
    #[test]
    fn uses_several_threads() {
        let ids = parallel_map(&[(); 8], 4, |_| {
            thread::sleep(Duration::from_millis(20));
            thread::current().id()
        });
        let distinct: std::collections::HashSet<_> = ids.into_iter().collect();
        assert!(distinct.len() > 1);
    }
}
