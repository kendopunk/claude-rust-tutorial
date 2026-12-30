//! # Answer 16.3: Sequential or concurrent?
//!
//! ## Why
//!
//! `tokio::join!` polls all three on the *same* task, so waiting overlaps, though CPU work
//! doesn't run in parallel. For a dynamic number of futures there's
//! `futures::future::join_all`.

use std::time::Duration;
use tokio::time::sleep;

async fn fetch(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    name.to_uppercase()
}

async fn dashboard() -> String {
    let (user, mail, news) =
        tokio::join!(fetch("user", 100), fetch("mail", 300), fetch("news", 200));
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
