//! # Answer 15.4: Message passing
//!
//! ## Why
//!
//! The original `tx` has to be dropped before receiving, or the loop waits for ever. Forgetting
//! this is the classic channel hang.

use std::sync::mpsc;
use std::thread;

fn gather(sources: Vec<Vec<i32>>) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();
    for source in sources {
        let tx = tx.clone();
        thread::spawn(move || {
            for item in source {
                tx.send(item).expect("receiver is alive");
            }
        });
    }
    drop(tx);
    let mut items: Vec<i32> = rx.into_iter().collect();
    items.sort_unstable();
    items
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
