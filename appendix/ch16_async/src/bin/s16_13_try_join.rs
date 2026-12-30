//! # Answer 16.13: Failing fast
//!
//! ## Why
//!
//! `try_join!` returns as soon as one branch gives `Err` and drops the others. All branches
//! need the same error type; use `map_err` if they differ. For a list of futures, use
//! `futures::future::try_join_all`.

use std::time::Duration;
use tokio::time::sleep;

async fn user(id: u32) -> Result<String, String> {
    sleep(Duration::from_millis(100)).await;
    if id == 0 {
        Err("no such user".into())
    } else {
        Ok(format!("user{id}"))
    }
}

async fn orders(id: u32) -> Result<Vec<u32>, String> {
    sleep(Duration::from_millis(500)).await;
    Ok(vec![id * 10, id * 10 + 1])
}

/// E.g. "user1: 2 orders".
async fn overview(id: u32) -> Result<String, String> {
    let (user, orders) = tokio::try_join!(user(id), orders(id))?;
    Ok(format!("{user}: {} orders", orders.len()))
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn succeeds_concurrently() {
        let start = tokio::time::Instant::now();
        assert_eq!(overview(1).await, Ok("user1: 2 orders".into()));
        assert_eq!(start.elapsed().as_millis() / 100, 5);
    }
    #[tokio::test(start_paused = true)]
    async fn fails_fast() {
        let start = tokio::time::Instant::now();
        assert_eq!(overview(0).await, Err("no such user".into()));
        assert_eq!(start.elapsed().as_millis() / 100, 1);
    }
}
