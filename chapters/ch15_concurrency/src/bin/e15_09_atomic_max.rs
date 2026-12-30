//! # 15.9: Compare-and-swap
//!
//! **Implement: replace each `todo!()`**
//!
//! `record` raises the high score if `score` is larger and returns whether it did. Implement it
//! with a `compare_exchange_weak` loop, or with a higher-level atomic method.
//!
//! ## Hints
//!
//! 1. Why is `if score > load() { store(score) }` wrong?
//! 2. `fetch_max` returns the *previous* value. What does that tell you?
//!
//! Check: `cargo ex 15 9`   Run `main`: `cargo ex run 15 9`

use std::sync::atomic::{AtomicU32, Ordering};

struct HighScore(AtomicU32);

impl HighScore {
    fn record(&self, score: u32) -> bool {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_thread() {
        let h = HighScore(AtomicU32::new(10));
        assert_eq!(
            [h.record(5), h.record(10), h.record(11)],
            [false, false, true]
        );
    }
    #[test]
    fn many_threads() {
        let h = HighScore(AtomicU32::new(0));
        std::thread::scope(|s| {
            for t in 0..8 {
                let h = &h;
                s.spawn(move || {
                    (0..5000).for_each(|i| {
                        h.record(i * 8 + t);
                    })
                });
            }
        });
        assert_eq!(h.0.into_inner(), 39_999);
    }
}
