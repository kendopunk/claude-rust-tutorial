//! # Answer 13.9: Writing your own adaptor
//!
//! ## Why
//!
//! Skipping *before* the next item, not after yielding, keeps the adaptor lazy: it never
//! consumes more than it needs. `nth(n - 1)` skips and fetches in one go.

struct Every<I> {
    inner: I,
    n: usize,
    started: bool,
}

impl<I: Iterator> Iterator for Every<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        if self.started {
            self.inner.nth(self.n - 1)
        } else {
            self.started = true;
            self.inner.next()
        }
    }
}

trait EveryExt: Iterator + Sized {
    /// Assume `n > 0`.
    fn every(self, n: usize) -> Every<Self> {
        Every {
            inner: self,
            n,
            started: false,
        }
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
