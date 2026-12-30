//! # Answer 16.6: Limiting how long you wait
//!
//! ## Why
//!
//! On timeout, the inner future is *dropped*, which cancels it at its current `.await`. Code
//! that has to leave things consistent must therefore tolerate being dropped at any await point
//! ("cancel safety").

use std::time::Duration;

#[derive(Debug, PartialEq)]
enum Outcome {
    Done(u32),
    Failed(String),
    TimedOut,
}

async fn limited(operation: impl Future<Output = Result<u32, String>>, limit: Duration) -> Outcome {
    match tokio::time::timeout(limit, operation).await {
        Ok(Ok(value)) => Outcome::Done(value),
        Ok(Err(e)) => Outcome::Failed(e),
        Err(_) => Outcome::TimedOut,
    }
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
