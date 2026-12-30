//! # Answer 13.10: Iterating from both ends
//!
//! ## Why
//!
//! With a half-open pair (`low..high`) emptiness is a single comparison, and both methods
//! shrink the same state. That gives you `rev()`, `next_back()` and `rfind()`.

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
        if self.low == self.high {
            return None;
        }
        self.high -= 1;
        Some(self.high + 1)
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.low == self.high {
            return None;
        }
        self.low += 1;
        Some(self.low)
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
