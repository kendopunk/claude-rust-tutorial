//! # Answer 16.1: Calling isn't running
//!
//! ## Why
//!
//! Calling an `async fn` only builds a future. `.await` drives it to completion and is allowed
//! only inside `async` contexts, so `total` has to be `async` as well.

async fn price(id: u32) -> u32 {
    tokio::task::yield_now().await;
    id * 10
}

async fn total(a: u32, b: u32) -> u32 {
    price(a).await + price(b).await
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn totals() {
        assert_eq!(total(1, 2).await, 30);
    }
}
