//! # Answer 16.7: Racing futures
//!
//! ## Why
//!
//! `select!` drops the futures that lose, so they should be cancel-safe; `mpsc::Receiver::recv`
//! is. `&mut stop` lets the same oneshot be polled again on the next round. By default,
//! `select!` picks at random among the ready branches.

use tokio::sync::{mpsc, oneshot};

async fn collect(mut rx: mpsc::Receiver<i32>, mut stop: oneshot::Receiver<()>) -> (Vec<i32>, bool) {
    let mut items = vec![];
    loop {
        tokio::select! {
            biased;
            _ = &mut stop => return (items, true),
            item = rx.recv() => match item {
                Some(item) => items.push(item),
                None => return (items, false),
            },
        }
    }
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
