//! # 16.15: Your own tiny executor
//!
//! **Implement: replace each `todo!()`**
//!
//! Write `block_on`, which drives a single future to completion on the current thread using
//! only `std`. While the future is pending, the thread must sleep, not spin.
//!
//! ## Hints
//!
//! 1. The `Wake` trait turns an `Arc<YourType>` into a `Waker`.
//! 2. `thread::park` and `unpark` are exactly a "sleep until woken" pair. What if `unpark`
//!    comes first?
//! 3. `std::pin::pin!` pins a future to the stack.
//!
//! Check: `cargo ex 16 15`   Run `main`: `cargo ex run 16 15`

use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        todo!()
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration;
    #[test]
    fn immediate() {
        assert_eq!(block_on(async { 1 + 1 }), 2);
    }
    #[test]
    fn woken_from_another_thread() {
        let (tx, rx) = futures::channel::oneshot::channel();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            tx.send("hello").unwrap();
        });
        let polls = std::cell::Cell::new(0);
        let mut rx = pin!(rx);
        let counted = std::future::poll_fn(|cx| {
            polls.set(polls.get() + 1);
            rx.as_mut().poll(cx)
        });
        assert_eq!(block_on(counted), Ok("hello"));
        assert!(
            polls.get() < 100,
            "polled {} times: is it spinning?",
            polls.get()
        );
    }
}
