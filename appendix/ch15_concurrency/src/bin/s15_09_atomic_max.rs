//! # Answer 15.9: Compare-and-swap
//!
//! ## Why
//!
//! Between `load` and `store` another thread may write a higher value, which you'd then
//! overwrite. `fetch_max` does it all in one atomic step. `fetch_update` is the general helper
//! that contains the CAS loop.

use std::sync::atomic::{AtomicU32, Ordering};

struct HighScore(AtomicU32);

impl HighScore {
    fn record(&self, score: u32) -> bool {
        self.0.fetch_max(score, Ordering::Relaxed) < score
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
