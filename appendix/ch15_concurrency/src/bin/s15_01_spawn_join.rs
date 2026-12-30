//! # Answer 15.1: Spawning and collecting results
//!
//! ## Why
//!
//! All threads must be spawned before the first `join`, so the handles are collected first. A
//! single lazy chain would spawn and join one thread at a time. `join` returns `Err` if the
//! thread panicked.

use std::thread;

fn sums(lists: Vec<Vec<u64>>) -> Vec<u64> {
    let handles: Vec<_> = lists
        .into_iter()
        .map(|list| thread::spawn(move || list.iter().sum::<u64>()))
        .collect();
    handles
        .into_iter()
        .map(|h| h.join().expect("worker panicked"))
        .collect()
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
