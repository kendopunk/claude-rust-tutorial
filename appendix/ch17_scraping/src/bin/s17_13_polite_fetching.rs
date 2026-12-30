//! # Answer 17.13: Rate limiting
//!
//! ## Why
//!
//! The rate limit concerns when requests start, not how many are open, which is a separate
//! limit (see `buffered` in chapter 16). Here each future sleeps until its own start time, and
//! `join_all` runs them concurrently and keeps the order. An `interval` tick before each
//! spawned task works too.

use futures::{StreamExt, stream};
use std::time::Duration;

async fn fetch_politely<F>(
    urls: Vec<String>,
    gap: Duration,
    fetch: impl Fn(String) -> F,
) -> Vec<String>
where
    F: Future<Output = String>,
{
    let start = tokio::time::Instant::now();
    let requests = urls.into_iter().zip(0u32..).map(|(url, i)| {
        let fetch = &fetch;
        async move {
            tokio::time::sleep_until(start + gap * i).await;
            fetch(url).await
        }
    });
    futures::future::join_all(requests).await
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;
    #[tokio::test(start_paused = true)]
    async fn spaces_requests() {
        let begin = tokio::time::Instant::now();
        let starts = RefCell::new(vec![]);
        let urls = ["a", "b", "c"].map(String::from).to_vec();
        let out = fetch_politely(urls, Duration::from_millis(100), |url| {
            starts.borrow_mut().push(begin.elapsed().as_millis() / 100);
            async move {
                tokio::time::sleep(Duration::from_millis(500)).await;
                url + "!"
            }
        })
        .await;
        assert_eq!(out, ["a!", "b!", "c!"]);
        assert_eq!(*starts.borrow(), [0, 1, 2]);
        assert_eq!(
            begin.elapsed().as_millis() / 100,
            7,
            "the requests should overlap"
        );
    }
}
