//! # 16.5: Implementing Future
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a future that returns `Pending` the first `remaining` times it's polled and then
//! completes with `"done"`. It has to be woken each time, or it will sleep for ever.
//!
//! ## Hints
//!
//! 1. Before returning `Pending`, somebody must arrange a wakeup. Here, you do that yourself.
//! 2. The waker is in the `Context`.
//!
//! Check: `cargo ex 16 5`   Run `main`: `cargo ex run 16 5`

use std::pin::Pin;
use std::task::{Context, Poll};

struct Countdown {
    remaining: u32,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration;
    #[tokio::test]
    async fn completes() {
        let result = tokio::time::timeout(Duration::from_secs(3), Countdown { remaining: 5 }).await;
        assert_eq!(result, Ok("done"), "was the waker called?");
    }
    #[test]
    fn counts_polls() {
        let mut f = Countdown { remaining: 2 };
        let mut cx = Context::from_waker(std::task::Waker::noop());
        let mut polls = 1;
        while Pin::new(&mut f).poll(&mut cx).is_pending() {
            polls += 1;
        }
        assert_eq!(polls, 3);
    }
}
