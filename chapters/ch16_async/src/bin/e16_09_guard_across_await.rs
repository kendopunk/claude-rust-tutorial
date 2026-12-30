//! # 16.9: A lock held across an await
//!
//! **Fix it: this file does not compile yet**
//!
//! `tokio::spawn` rejects this future, because a `std::sync::MutexGuard` is alive at an
//! `.await`. Keep the std mutex, and don't hold the lock while waiting.
//!
//! ## Hints
//!
//! 1. Everything that's alive across an `.await` becomes part of the future.
//! 2. Limit the guard to an inner block. Is calling `drop(guard)` enough? Try it.
//!
//! Check: `cargo ex 16 9`   Run `main`: `cargo ex run 16 9`

use std::sync::{Arc, Mutex};

async fn save(n: u32) {
    tokio::task::yield_now().await;
}

async fn increment(counter: Arc<Mutex<u32>>) {
    let mut guard = counter.lock().unwrap();
    *guard += 1;
    save(*guard).await;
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
