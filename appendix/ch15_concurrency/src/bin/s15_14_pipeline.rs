//! # Answer 15.14: A pipeline with back pressure
//!
//! ## Why
//!
//! A bounded channel limits memory and makes fast stages wait for slow ones. Shutdown travels
//! both ways: a dropped sender ends the downstream loop, and a dropped receiver makes the
//! upstream `send` fail.

use std::sync::mpsc::{Receiver, sync_channel};
use std::thread;

/// Starts a thread sending 1..=n, through a channel with room for `capacity` items.
fn produce(n: u64, capacity: usize) -> Receiver<u64> {
    let (tx, rx) = sync_channel(capacity);
    thread::spawn(move || {
        for i in 1..=n {
            if tx.send(i).is_err() {
                break;
            }
        }
    });
    rx
}

fn square(input: Receiver<u64>, capacity: usize) -> Receiver<u64> {
    let (tx, rx) = sync_channel(capacity);
    thread::spawn(move || {
        for x in input {
            if tx.send(x * x).is_err() {
                break;
            }
        }
    });
    rx
}

fn sum_of_squares(n: u64) -> u64 {
    square(produce(n, 4), 4).iter().sum()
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
