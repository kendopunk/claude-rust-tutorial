//! # Answer 16.11: Limited concurrency with streams
//!
//! ## Why
//!
//! `map` creates futures, and `buffered(limit)` polls up to `limit` of them concurrently,
//! yielding in order. `buffer_unordered` yields in order of completion and is better if the
//! order doesn't matter, as a slow item doesn't block the rest.

use futures::{StreamExt, stream};

async fn fetch_all<F>(ids: Vec<u32>, limit: usize, fetch: impl Fn(u32) -> F) -> Vec<String>
where
    F: Future<Output = String>,
{
    stream::iter(ids).map(fetch).buffered(limit).collect().await
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::Cell;
    use std::time::Duration;
    #[tokio::test(start_paused = true)]
    async fn respects_limit_and_order() {
        let (active, peak) = (Cell::new(0), Cell::new(0));
        let start = tokio::time::Instant::now();
        let out = fetch_all((0..6).collect(), 3, |id| {
            let (active, peak) = (&active, &peak);
            async move {
                active.set(active.get() + 1);
                peak.set(peak.get().max(active.get()));
                tokio::time::sleep(Duration::from_millis(100)).await;
                active.set(active.get() - 1);
                format!("#{id}")
            }
        })
        .await;
        assert_eq!(out, ["#0", "#1", "#2", "#3", "#4", "#5"]);
        assert_eq!(peak.get(), 3);
        assert_eq!(start.elapsed().as_millis() / 100, 2);
    }
}
