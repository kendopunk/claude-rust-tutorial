//! # Answer 13.8: Running state with scan
//!
//! ## Why
//!
//! `scan` is `fold` that emits every step, and returning `None` ends it. In edition 2024, `impl
//! Iterator` automatically captures the lifetime of `transactions`; older editions needed `+
//! '_`.

fn balances(start: i64, transactions: &[i64]) -> impl Iterator<Item = i64> {
    transactions.iter().scan(start, |balance, t| {
        *balance += t;
        (*balance >= 0).then_some(*balance)
    })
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
