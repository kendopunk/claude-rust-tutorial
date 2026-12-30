//! # 16.10: Consuming a stream
//!
//! **Implement: replace each `todo!()`**
//!
//! A stream is an async iterator. Sum the even numbers, with a `while let` loop. Then write
//! `first_words`, using stream combinators only: the uppercased first word of each non-blank
//! line, for at most `n` lines.
//!
//! ## Hints
//!
//! 1. `StreamExt` supplies `next`, `map`, `take`, `collect` and others.
//! 2. `filter_map` on a stream expects a closure that returns a *future*. `std::future::ready`
//!    is handy.
//!
//! Check: `cargo ex 16 10`   Run `main`: `cargo ex run 16 10`

use futures::{Stream, StreamExt};

async fn sum_even(mut numbers: impl Stream<Item = u32> + Unpin) -> u32 {
    todo!()
}

async fn first_words(lines: impl Stream<Item = String>, n: usize) -> Vec<String> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use futures::stream;
    #[tokio::test]
    async fn sums() {
        assert_eq!(sum_even(stream::iter(1..=6)).await, 12);
    }
    #[tokio::test]
    async fn words() {
        let lines = ["get it", "", " put x", "del"].map(String::from);
        assert_eq!(first_words(stream::iter(lines), 2).await, ["GET", "PUT"]);
    }
}
