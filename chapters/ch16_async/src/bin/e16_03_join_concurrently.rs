//! # 16.3: Sequential or concurrent?
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `dashboard` awaits three independent requests one after the other, taking 600 ms. Make it
//! take only as long as the slowest one. (The test uses Tokio's paused clock, so it runs
//! instantly.)
//!
//! ## Hints
//!
//! 1. Consecutive `.await`s are sequential.
//! 2. A macro in `tokio` waits for several futures at the same time.
//!
//! Check: `cargo ex 16 3`   Run `main`: `cargo ex run 16 3`

use std::time::Duration;
use tokio::time::sleep;

async fn fetch(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    name.to_uppercase()
}

async fn dashboard() -> String {
    let user = fetch("user", 100).await;
    let mail = fetch("mail", 300).await;
    let news = fetch("news", 200).await;
    format!("{user} {mail} {news}")
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn overlaps() {
        let start = tokio::time::Instant::now();
        assert_eq!(dashboard().await, "USER MAIL NEWS");
        assert_eq!(start.elapsed().as_millis() / 10, 30);
    }
}
