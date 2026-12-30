//! # 16.13: Failing fast
//!
//! **Implement: replace each `todo!()`**
//!
//! Load the user and orders concurrently. If either fails, return the error at once rather than
//! waiting for the other.
//!
//! ## Hints
//!
//! 1. `tokio::join!` always waits for all. Which variant knows about `Result`?
//!
//! Check: `cargo ex 16 13`   Run `main`: `cargo ex run 16 13`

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
    todo!()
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
