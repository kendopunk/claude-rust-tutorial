//! # 16.6: Limiting how long you wait
//!
//! **Implement: replace each `todo!()`**
//!
//! Wait for `operation` for at most `limit`. Distinguish the three outcomes.
//!
//! ## Hints
//!
//! 1. `tokio::time::timeout` wraps a future, and its output is a `Result` around the original
//!    output.
//! 2. Match on the nested result.
//!
//! Check: `cargo ex 16 6`   Run `main`: `cargo ex run 16 6`

use std::time::Duration;

#[derive(Debug, PartialEq)]
enum Outcome {
    Done(u32),
    Failed(String),
    TimedOut,
}

async fn limited(operation: impl Future<Output = Result<u32, String>>, limit: Duration) -> Outcome {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn after(ms: u64, r: Result<u32, String>) -> Result<u32, String> {
        tokio::time::sleep(Duration::from_millis(ms)).await;
        r
    }
    #[tokio::test(start_paused = true)]
    async fn outcomes() {
        let limit = Duration::from_millis(100);
        assert_eq!(limited(after(50, Ok(1)), limit).await, Outcome::Done(1));
        assert_eq!(
            limited(after(50, Err("no".into())), limit).await,
            Outcome::Failed("no".into())
        );
        assert_eq!(limited(after(500, Ok(1)), limit).await, Outcome::TimedOut);
    }
}
