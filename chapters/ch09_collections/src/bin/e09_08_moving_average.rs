//! # 9.8: A bounded history with VecDeque
//!
//! **Implement: replace each `todo!()`**
//!
//! Keep the latest `size` readings and return their average after each new one. Each `push`
//! must be O(1).
//!
//! ## Hints
//!
//! 1. Which end is cheap to remove from in a `Vec`? And in a `VecDeque`?
//! 2. Do you need to re-add everything each time?
//!
//! Check: `cargo ex 9 8`   Run `main`: `cargo ex run 9 8`

use std::collections::VecDeque;

struct MovingAverage {
    size: usize,
    window: VecDeque<i64>,
    sum: i64,
}

impl MovingAverage {
    /// Assume `size > 0`.
    fn new(size: usize) -> Self {
        Self {
            size,
            window: VecDeque::with_capacity(size),
            sum: 0,
        }
    }

    fn push(&mut self, value: i64) -> f64 {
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
    fn averages() {
        let mut m = MovingAverage::new(3);
        assert_eq!(
            [1, 10, 4, 7, -2].map(|v| m.push(v)),
            [1.0, 5.5, 5.0, 7.0, 3.0]
        );
        assert_eq!(m.window.len(), 3);
    }
}
