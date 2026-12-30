//! # Answer 16.4: Spawning tasks
//!
//! ## Why
//!
//! Spawned tasks start right away and may run in parallel on a multi-threaded runtime. A panic
//! is caught at the task boundary and appears as a `JoinError`. Awaiting the handles in order
//! keeps results in order, while the tasks run concurrently.

async fn work(n: u32) -> u32 {
    tokio::task::yield_now().await;
    if n == 13 {
        panic!("unlucky (this panic is expected)");
    }
    n * n
}

async fn run_all(items: Vec<u32>) -> Vec<Option<u32>> {
    let handles: Vec<_> = items.into_iter().map(|n| tokio::spawn(work(n))).collect();
    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.ok());
    }
    results
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn isolates_panics() {
        assert_eq!(run_all(vec![2, 13, 4]).await, [Some(4), None, Some(16)]);
    }
}
