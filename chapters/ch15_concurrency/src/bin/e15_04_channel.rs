//! # 15.4: Message passing
//!
//! **Implement: replace each `todo!()`**
//!
//! Several producer threads send their items through one channel. Return all of the received
//! items, sorted. Receive with a `for` loop (or iterator) over the receiver.
//!
//! ## Hints
//!
//! 1. Each producer needs its own `Sender`; clone it.
//! 2. The loop over the receiver ends when *every* sender has been dropped. Do you still hold
//!    one?
//!
//! Check: `cargo ex 15 4`   Run `main`: `cargo ex run 15 4`

use std::sync::mpsc;
use std::thread;

fn gather(sources: Vec<Vec<i32>>) -> Vec<i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gathers() {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || tx.send(gather(vec![vec![5, 1], vec![], vec![3, 4, 2]])));
        let items = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("gather panicked or never finished: is a sender still alive?");
        assert_eq!(items, [1, 2, 3, 4, 5]);
    }
}
