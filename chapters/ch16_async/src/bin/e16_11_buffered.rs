//! # 16.11: Limited concurrency with streams
//!
//! **Implement: replace each `todo!()`**
//!
//! Fetch all the ids with at most `limit` requests in flight, returning results in input order.
//!
//! ## Hints
//!
//! 1. Turn the ids into a stream of *futures* first.
//! 2. `buffered` and `buffer_unordered` differ in one respect.
//!
//! Check: `cargo ex 16 11`   Run `main`: `cargo ex run 16 11`

use futures::{StreamExt, stream};

async fn fetch_all<F>(ids: Vec<u32>, limit: usize, fetch: impl Fn(u32) -> F) -> Vec<String>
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
