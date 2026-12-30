//! # Answer 15.8: Many readers, few writers
//!
//! ## Why
//!
//! This is the "check, lock, check again" pattern: the second look happens in `entry` under the
//! write lock. `RwLock` can't be upgraded, and requesting `write` while holding `read` on the
//! same thread deadlocks. Note that `compute` runs under the lock, so slow computations block
//! everyone.

use std::collections::HashMap;
use std::sync::RwLock;

#[derive(Default)]
struct Cache {
    map: RwLock<HashMap<u32, String>>,
}

impl Cache {
    fn get_or_compute(&self, key: u32, compute: impl FnOnce(u32) -> String) -> String {
        let cached = self.map.read().unwrap().get(&key).cloned();
        if let Some(value) = cached {
            return value;
        }
        let mut map = self.map.write().unwrap();
        map.entry(key).or_insert_with(|| compute(key)).clone()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::atomic::{AtomicU32, Ordering};
    #[test]
    fn computes_once() {
        let (cache, calls) = (Cache::default(), AtomicU32::new(0));
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let v = cache.get_or_compute(7, |k| {
                        calls.fetch_add(1, Ordering::Relaxed);
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        format!("#{k}")
                    });
                    assert_eq!(v, "#7");
                });
            }
        });
        assert_eq!(calls.into_inner(), 1);
    }
    #[test]
    fn hits_need_only_a_read_lock() {
        let cache = Cache::default();
        cache.map.write().unwrap().insert(1, "one".into());
        let reader = cache.map.read().unwrap();
        // With a reader active, taking the write lock would hang; try on another thread.
        std::thread::scope(|s| {
            let h = s.spawn(|| cache.get_or_compute(1, |_| unreachable!()));
            let start = std::time::Instant::now();
            while !h.is_finished() && start.elapsed().as_secs() < 3 {
                std::thread::yield_now();
            }
            let finished = h.is_finished();
            drop(reader);
            assert!(finished, "a cache hit waited for a write lock");
        });
    }
}
