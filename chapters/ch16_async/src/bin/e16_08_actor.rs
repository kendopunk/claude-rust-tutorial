//! # 16.8: The actor pattern
//!
//! **Implement: replace each `todo!()`**
//!
//! A task owns the counter, and others talk to it through messages. Implement the loop of the
//! actor, and the `Handle` methods. No locks.
//!
//! ## Hints
//!
//! 1. For a reply, the sender puts the sending half of a `oneshot` channel into the message.
//! 2. When does the actor's loop end?
//!
//! Check: `cargo ex 16 8`   Run `main`: `cargo ex run 16 8`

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
    todo!()
}

impl Handle {
    fn start() -> Self {
        let (tx, rx) = mpsc::channel(16);
        tokio::spawn(run_actor(rx));
        Handle { tx }
    }

    async fn add(&self, n: i64) {
        todo!()
    }

    async fn get(&self) -> i64 {
        todo!()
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
