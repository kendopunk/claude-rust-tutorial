//! # Answer 16.5: Implementing Future
//!
//! ## Why
//!
//! The contract: return `Pending` only after ensuring that the waker will be called.
//! `wake_by_ref` immediately asks to be polled again, like `yield_now`. Real futures hand the
//! waker to a timer or an I/O driver. As `Countdown` is `Unpin`, the fields are accessible
//! through `Pin<&mut Self>`.

use std::pin::Pin;
use std::task::{Context, Poll};

struct Countdown {
    remaining: u32,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining == 0 {
            return Poll::Ready("done");
        }
        self.remaining -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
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
