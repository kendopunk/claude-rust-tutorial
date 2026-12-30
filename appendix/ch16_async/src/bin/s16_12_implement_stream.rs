//! # Answer 16.12: Implementing Stream
//!
//! ## Why
//!
//! State that lives across polls belongs in the struct, since locals are lost at each `return`.
//! `ready!` returns early on `Pending`, passing on the inner stream's wakeup promise. The
//! `Unpin` bound spares us pin projection; without it you'd use `pin-project`.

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
        loop {
            let Some(item) = ready!(self.inner.poll_next_unpin(cx)) else {
                return Poll::Ready(None);
            };
            match self.first.take() {
                Some(first) => return Poll::Ready(Some((first, item))),
                None => self.first = Some(item),
            }
        }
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
