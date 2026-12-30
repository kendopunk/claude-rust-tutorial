//! # 17.13: Rate limiting
//!
//! **Implement: replace each `todo!()`**
//!
//! Fetch URLs concurrently while *starting* at most one request per `gap`. The first starts
//! right away. Return the results in input order. (The test uses a paused clock.)
//!
//! ## Hints
//!
//! 1. When should request number i start, relative to the first one?
//! 2. Let each future wait for its own start time, then let them all overlap.
//!
//! Check: `cargo ex 17 13`   Run `main`: `cargo ex run 17 13`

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
    todo!()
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
