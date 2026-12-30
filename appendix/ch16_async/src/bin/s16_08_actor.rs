//! # Answer 16.8: The actor pattern
//!
//! ## Why
//!
//! State owned by one task needs no `Mutex`, as messages are processed one after another. The
//! loop ends when all handles have been dropped. The bounded channel creates back pressure.

use tokio::sync::{mpsc, oneshot};

enum Message {
    Add(i64),
    Get(oneshot::Sender<i64>),
}

#[derive(Clone)]
struct Handle {
    tx: mpsc::Sender<Message>,
}

async fn run_actor(mut rx: mpsc::Receiver<Message>) {
    let mut total = 0;
    while let Some(message) = rx.recv().await {
        match message {
            Message::Add(n) => total += n,
            Message::Get(reply) => {
                // The asker may have lost interest; that's fine.
                let _ = reply.send(total);
            }
        }
    }
}

impl Handle {
    fn start() -> Self {
        let (tx, rx) = mpsc::channel(16);
        tokio::spawn(run_actor(rx));
        Handle { tx }
    }

    async fn add(&self, n: i64) {
        self.tx
            .send(Message::Add(n))
            .await
            .expect("actor is running");
    }

    async fn get(&self) -> i64 {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Message::Get(tx))
            .await
            .expect("actor is running");
        rx.await.expect("actor replies")
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn counts() {
        let counter = Handle::start();
        let tasks: Vec<_> = (1..=10)
            .map(|i| {
                let counter = counter.clone();
                tokio::spawn(async move { counter.add(i).await })
            })
            .collect();
        for t in tasks {
            t.await.unwrap();
        }
        assert_eq!(counter.get().await, 55);
    }
}
