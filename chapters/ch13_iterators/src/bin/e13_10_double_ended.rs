//! # 13.10: Iterating from both ends
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement `Iterator` and `DoubleEndedIterator` for a countdown over the values `from,
//! from-1, ..., 1`. The two ends must meet correctly.
//!
//! ## Hints
//!
//! 1. Track both ends of the remaining range.
//! 2. Each value may be yielded only once, whichever end it's taken from.
//!
//! Check: `cargo ex 13 10`   Run `main`: `cargo ex run 13 10`

struct Countdown {
    /// The remaining values are `low + 1 ..= high`.
    low: u32,
    high: u32,
}

impl Countdown {
    fn new(from: u32) -> Self {
        Countdown { low: 0, high: from }
    }
}

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        todo!()
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_directions() {
        assert_eq!(Countdown::new(3).collect::<Vec<_>>(), [3, 2, 1]);
        assert_eq!(Countdown::new(3).rev().collect::<Vec<_>>(), [1, 2, 3]);
    }
    #[test]
    fn meets_in_the_middle() {
        let mut c = Countdown::new(3);
        assert_eq!(
            (c.next(), c.next_back(), c.next()),
            (Some(3), Some(1), Some(2))
        );
        assert_eq!((c.next(), c.next_back()), (None, None));
    }
}
