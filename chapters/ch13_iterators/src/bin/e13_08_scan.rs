//! # 13.8: Running state with scan
//!
//! **Implement: replace each `todo!()`**
//!
//! `balances` yields the balance after each transaction, stopping before the first one that
//! would make it negative. Return a lazy iterator, not a vector.
//!
//! ## Hints
//!
//! 1. `scan` passes `&mut` state to its closure. How does the closure end the iteration?
//! 2. Return `impl Iterator<Item = i64>`.
//!
//! Check: `cargo ex 13 8`   Run `main`: `cargo ex run 13 8`

fn balances(start: i64, transactions: &[i64]) -> impl Iterator<Item = i64> {
    std::iter::from_fn(|| todo!())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs() {
        assert_eq!(balances(10, &[5, -15, 3]).collect::<Vec<_>>(), [15, 0, 3]);
        assert_eq!(balances(10, &[5, -16, 99]).collect::<Vec<_>>(), [15]);
    }
}
