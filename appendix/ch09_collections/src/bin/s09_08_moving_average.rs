//! # Answer 9.8: A bounded history with VecDeque
//!
//! ## Why
//!
//! `VecDeque` is a ring buffer with O(1) operations at both ends. Maintaining a running sum
//! avoids re-summing. With floats a running sum drifts slowly, but with integers it's exact.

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
        if self.window.len() == self.size
            && let Some(oldest) = self.window.pop_front()
        {
            self.sum -= oldest;
        }
        self.window.push_back(value);
        self.sum += value;
        self.sum as f64 / self.window.len() as f64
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
