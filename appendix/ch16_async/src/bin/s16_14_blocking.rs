//! # Answer 16.14: Don't block the runtime
//!
//! ## Why
//!
//! `spawn_blocking` runs the closure on a dedicated pool and returns an awaitable handle,
//! leaving the async worker free. Use it for blocking I/O and moderate CPU work; for heavy
//! computation, consider `rayon`.

use std::time::Duration;

/// Stands for any long blocking call. Don't change it.
fn slow_checksum(data: &[u8]) -> u32 {
    std::thread::sleep(Duration::from_millis(200));
    data.iter().map(|&b| u32::from(b)).sum()
}

async fn checksum(data: Vec<u8>) -> u32 {
    tokio::task::spawn_blocking(move || slow_checksum(&data))
        .await
        .expect("checksum doesn't panic")
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn heartbeat_keeps_going() {
        let mut beats = 0;
        let mut interval = tokio::time::interval(Duration::from_millis(10));
        let work = checksum(vec![1, 2, 3]);
        tokio::pin!(work);
        let sum = loop {
            tokio::select! {
                sum = &mut work => break sum,
                _ = interval.tick() => beats += 1,
            }
        };
        assert_eq!(sum, 6);
        assert!(
            beats >= 3,
            "only {beats} heartbeats: the runtime was blocked"
        );
    }
}
