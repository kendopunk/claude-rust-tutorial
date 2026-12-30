//! # 13.14: Generating sequences
//!
//! **Implement: replace each `todo!()`**
//!
//! `collatz(n)` yields the sequence from `n` down to and including 1 (halve even numbers, else
//! 3n+1). `chunks_of` splits an iterator's items into vectors of `size`, using
//! `std::iter::from_fn`.
//!
//! ## Hints
//!
//! 1. `std::iter::successors` takes a first value and a function returning the next as an
//!    `Option`.
//! 2. In `chunks_of`, `by_ref` lets you take some items without giving up the iterator.
//!
//! Check: `cargo ex 13 14`   Run `main`: `cargo ex run 13 14`

/// Assume `n >= 1`.
fn collatz(n: u64) -> impl Iterator<Item = u64> {
    std::iter::from_fn(|| todo!())
}

/// Assume `size > 0`.
fn chunks_of<T>(mut items: impl Iterator<Item = T>, size: usize) -> impl Iterator<Item = Vec<T>> {
    std::iter::from_fn(|| todo!())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence() {
        assert_eq!(
            collatz(6).collect::<Vec<_>>(),
            [6, 3, 10, 5, 16, 8, 4, 2, 1]
        );
        assert_eq!(collatz(1).count(), 1);
    }
    #[test]
    fn chunks() {
        assert_eq!(
            chunks_of(1..=5, 2).collect::<Vec<_>>(),
            [vec![1, 2], vec![3, 4], vec![5]]
        );
        assert_eq!(chunks_of("".chars(), 2).count(), 0);
    }
}
