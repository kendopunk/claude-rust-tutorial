//! # 16.1: Calling isn't running
//!
//! **Fix it: this file does not compile yet**
//!
//! Fix both functions. They run on Tokio, but the syntax belongs to the language.
//!
//! ## Hints
//!
//! 1. What is the type of `price(id)`, without anything after it?
//! 2. Where is `.await` allowed?
//!
//! Check: `cargo ex 16 1`   Run `main`: `cargo ex run 16 1`

async fn price(id: u32) -> u32 {
    tokio::task::yield_now().await;
    id * 10
}

fn total(a: u32, b: u32) -> u32 {
    price(a) + price(b)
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
