//! # 16.7: Racing futures
//!
//! **Implement: replace each `todo!()`**
//!
//! Collect numbers from `rx` until either the channel closes or `stop` fires. Return the
//! numbers, and `true` if `stop` ended it. If both are ready, `stop` takes priority.
//!
//! ## Hints
//!
//! 1. `tokio::select!` runs the branch of whichever future finishes first.
//! 2. To poll the same `stop` receiver on every iteration, pass it by mutable reference.
//! 3. `biased;` makes the branch order matter.
//!
//! Check: `cargo ex 16 7`   Run `main`: `cargo ex run 16 7`

use tokio::sync::{mpsc, oneshot};

async fn collect(mut rx: mpsc::Receiver<i32>, mut stop: oneshot::Receiver<()>) -> (Vec<i32>, bool) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration;
    #[tokio::test(start_paused = true)]
    async fn stops() {
        let (tx, rx) = mpsc::channel(8);
        let (stop_tx, stop_rx) = oneshot::channel();
        let task = tokio::spawn(collect(rx, stop_rx));
        for i in 0..3 {
            tx.send(i).await.unwrap();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        stop_tx.send(()).unwrap();
        assert_eq!(task.await.unwrap(), (vec![0, 1, 2], true));
    }
    #[tokio::test]
    async fn channel_closes() {
        let (tx, rx) = mpsc::channel(8);
        let (_stop_tx, stop_rx) = oneshot::channel();
        tx.send(7).await.unwrap();
        drop(tx);
        assert_eq!(collect(rx, stop_rx).await, (vec![7], false));
    }
}
