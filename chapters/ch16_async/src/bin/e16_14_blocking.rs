//! # 16.14: Don't block the runtime
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `checksum` hogs the only runtime thread, so the heartbeat can't tick while it's running.
//! Move the blocking work to where it's allowed to block.
//!
//! ## Hints
//!
//! 1. Async code must reach an `.await` often. A thread's `sleep` or a heavy loop never does.
//! 2. Tokio has a separate thread pool for such work.
//!
//! Check: `cargo ex 16 14`   Run `main`: `cargo ex run 16 14`

use std::time::Duration;

/// Stands for any long blocking call. Don't change it.
fn slow_checksum(data: &[u8]) -> u32 {
    std::thread::sleep(Duration::from_millis(200));
    data.iter().map(|&b| u32::from(b)).sum()
}

async fn checksum(data: Vec<u8>) -> u32 {
    slow_checksum(&data)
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
