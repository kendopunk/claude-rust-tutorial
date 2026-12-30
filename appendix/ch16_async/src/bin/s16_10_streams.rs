//! # Answer 16.10: Consuming a stream
//!
//! ## Why
//!
//! There's no `for await` in stable Rust, so `while let Some(x) = s.next().await` is the
//! standard loop. `next` requires `Unpin`. In `filter_map`, the async closure result allows
//! awaiting inside; `ready(..)` wraps an immediate value.

use futures::{Stream, StreamExt};

async fn sum_even(mut numbers: impl Stream<Item = u32> + Unpin) -> u32 {
    let mut sum = 0;
    while let Some(n) = numbers.next().await {
        if n % 2 == 0 {
            sum += n;
        }
    }
    sum
}

async fn first_words(lines: impl Stream<Item = String>, n: usize) -> Vec<String> {
    lines
        .filter_map(|line| {
            std::future::ready(line.split_whitespace().next().map(str::to_uppercase))
        })
        .take(n)
        .collect()
        .await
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
