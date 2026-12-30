//! # 15.10: Waiting for a condition
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a gate: `wait` blocks until some thread calls `open`, and returns immediately if
//! it's already open. Don't poll or sleep.
//!
//! ## Hints
//!
//! 1. A `Condvar` is always used together with a `Mutex` that protects the condition.
//! 2. Wakeups can be spurious, so check the condition again. `wait_while` does this for you.
//!
//! Check: `cargo ex 15 10`   Run `main`: `cargo ex run 15 10`

use std::sync::{Condvar, Mutex};

#[derive(Default)]
struct Gate {
    is_open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn open(&self) {
        todo!()
    }

    fn wait(&self) {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::{Arc, mpsc};
    use std::time::Duration;
    #[test]
    fn blocks_until_open() {
        let gate = Arc::new(Gate::default());
        let (tx, rx) = mpsc::channel();
        for _ in 0..3 {
            let (gate, tx) = (Arc::clone(&gate), tx.clone());
            std::thread::spawn(move || {
                gate.wait();
                tx.send(()).unwrap();
            });
        }
        assert_eq!(
            rx.recv_timeout(Duration::from_millis(50)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        gate.open();
        for _ in 0..3 {
            rx.recv_timeout(Duration::from_secs(5))
                .expect("a waiter was never woken");
        }
        gate.wait();
    }
}
