//! # Answer 16.15: Your own tiny executor
//!
//! ## Why
//!
//! This is the essence of an executor: poll, sleep until woken, repeat. `unpark` leaves a
//! token, so a wakeup between `poll` and `park` isn't lost. `park` may return spuriously, which
//! just leads to an extra, harmless poll.

use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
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
