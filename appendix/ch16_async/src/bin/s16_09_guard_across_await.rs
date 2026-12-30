//! # Answer 16.9: A lock held across an await
//!
//! ## Why
//!
//! The guard isn't `Send`, so the future isn't either. Even if it compiled, holding a blocking
//! lock while suspended could stall or deadlock the runtime. A block ends the guard's scope
//! before the `.await`. Use `tokio::sync::Mutex` only if you really have to hold a lock across
//! an await.

use std::sync::{Arc, Mutex};

async fn save(n: u32) {
    tokio::task::yield_now().await;
}

async fn increment(counter: Arc<Mutex<u32>>) {
    let current = {
        let mut guard = counter.lock().unwrap();
        *guard += 1;
        *guard
    };
    save(current).await;
}

async fn run(n: usize) -> u32 {
    let counter = Arc::new(Mutex::new(0));
    let tasks: Vec<_> = (0..n)
        .map(|_| tokio::spawn(increment(Arc::clone(&counter))))
        .collect();
    for t in tasks {
        t.await.unwrap();
    }
    let total = *counter.lock().unwrap();
    total
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn increments() {
        assert_eq!(run(20).await, 20);
    }
}
