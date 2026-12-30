//! # Answer 15.15: A parallel map that keeps order
//!
//! ## Why
//!
//! `fetch_add` on an index is a very simple work queue. Every thread keeps its own list of
//! pairs, so no lock is needed. The bounds say it all: `T: Sync` (shared by reference), `R:
//! Send` (moved back), `F: Sync` (called from several threads). For production use there is
//! `rayon`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// Assume `threads > 0`.
fn parallel_map<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let mut results: Vec<(usize, R)> = thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut local = vec![];
                    while let Some((i, item)) = {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        items.get(i).map(|item| (i, item))
                    } {
                        local.push((i, f(item)));
                    }
                    local
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    results.sort_unstable_by_key(|(i, _)| *i);
    results.into_iter().map(|(_, r)| r).collect()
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
