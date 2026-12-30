//! # 13.9: Writing your own adaptor
//!
//! **Implement: replace each `todo!()`**
//!
//! Add `.every(n)` to all iterators: it yields the 1st, (n+1)th, (2n+1)th item and so on.
//! Implement it by hand rather than by calling `step_by`.
//!
//! ## Hints
//!
//! 1. You need two things: a struct that wraps the inner iterator, and an extension trait with
//!    a blanket impl.
//! 2. After yielding an item, how many must be skipped before the next? And must that happen
//!    now or later?
//!
//! Check: `cargo ex 13 9`   Run `main`: `cargo ex run 13 9`

struct Every<I> {
    inner: I,
    n: usize,
    started: bool,
}

impl<I: Iterator> Iterator for Every<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        todo!()
    }
}

trait EveryExt: Iterator + Sized {
    /// Assume `n > 0`.
    fn every(self, n: usize) -> Every<Self> {
        todo!()
    }
}

impl<I: Iterator> EveryExt for I {}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_every_nth() {
        assert_eq!((0..10).every(3).collect::<Vec<_>>(), [0, 3, 6, 9]);
        assert_eq!("abcde".chars().every(2).collect::<String>(), "ace");
        assert_eq!((0..3).every(1).count(), 3);
    }
    #[test]
    fn is_lazy() {
        let mut source = 0..10;
        assert_eq!(source.by_ref().every(3).next(), Some(0));
        assert_eq!(source.next(), Some(1));
    }
}
