//! # 16.12: Implementing Stream
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a stream adaptor `Pairs` that groups an inner stream's items in twos. An unpaired
//! last item is dropped.
//!
//! ## Hints
//!
//! 1. Loop: poll the inner stream until it gives `Pending`, ends, or you have a pair.
//! 2. Between polls, the first half has to be stored in the struct.
//! 3. If the inner poll says `Pending`, it has already arranged the wakeup.
//!
//! Check: `cargo ex 16 12`   Run `main`: `cargo ex run 16 12`

use futures::{Stream, StreamExt};
use std::pin::Pin;
use std::task::{Context, Poll, ready};

struct Pairs<S: Stream> {
    inner: S,
    first: Option<S::Item>,
}

impl<S> Stream for Pairs<S>
where
    S: Stream + Unpin,
    S::Item: Unpin,
{
    type Item = (S::Item, S::Item);

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use futures::stream;
    #[tokio::test]
    async fn pairs_up() {
        let s = Pairs {
            inner: stream::iter(1..=5),
            first: None,
        };
        assert_eq!(s.collect::<Vec<_>>().await, [(1, 2), (3, 4)]);
    }
    #[tokio::test(start_paused = true)]
    async fn survives_pending() {
        let slow = Box::pin(stream::iter(1..=4).then(|i| async move {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            i
        }));
        let s = Pairs {
            inner: slow,
            first: None,
        };
        assert_eq!(s.collect::<Vec<_>>().await, [(1, 2), (3, 4)]);
    }
}
