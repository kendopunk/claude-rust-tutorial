//! # 15.14: A pipeline with back pressure
//!
//! **Implement: replace each `todo!()`**
//!
//! Connect three stages with *bounded* channels: a producer thread that sends 1..=n, a worker
//! thread that squares each number, and the calling thread, which sums the results. The
//! producer must stop when the receiving side goes away.
//!
//! ## Hints
//!
//! 1. `sync_channel(k)` blocks the sender when `k` items are waiting.
//! 2. `send` returns an error if the receiver has been dropped. That's the signal to stop.
//!
//! Check: `cargo ex 15 14`   Run `main`: `cargo ex run 15 14`

use std::sync::mpsc::{Receiver, sync_channel};
use std::thread;

/// Starts a thread sending 1..=n, through a channel with room for `capacity` items.
fn produce(n: u64, capacity: usize) -> Receiver<u64> {
    todo!()
}

fn square(input: Receiver<u64>, capacity: usize) -> Receiver<u64> {
    todo!()
}

fn sum_of_squares(n: u64) -> u64 {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_of_squares(100), 338_350);
        assert_eq!(sum_of_squares(0), 0);
    }
    #[test]
    fn early_exit() {
        let first: Vec<u64> = square(produce(u64::MAX, 2), 2)
            .into_iter()
            .take(3)
            .collect();
        assert_eq!(first, [1, 4, 9]);
    }
}
