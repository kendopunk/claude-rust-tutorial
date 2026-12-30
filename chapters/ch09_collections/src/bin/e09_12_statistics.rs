//! # 9.12: Median and mode
//!
//! **Implement: replace each `todo!()`**
//!
//! Compute the median (the mean of the two middle values if the count is even) and the mode
//! (the most frequent value; on a tie, the smallest). Return `None` for empty input.
//!
//! ## Hints
//!
//! 1. The median needs sorted data; a function that receives `&[i32]` must copy it first.
//! 2. For the tie-break, make the comparison key a tuple.
//!
//! Check: `cargo ex 9 12`   Run `main`: `cargo ex run 9 12`

use std::cmp::Reverse;
use std::collections::HashMap;

fn median(values: &[i32]) -> Option<f64> {
    todo!()
}

fn mode(values: &[i32]) -> Option<i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medians() {
        assert_eq!(median(&[5, 1, 3]), Some(3.0));
        assert_eq!(median(&[4, 1, 3, 2]), Some(2.5));
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[i32::MAX, i32::MAX]), Some(f64::from(i32::MAX)));
    }
    #[test]
    fn modes() {
        assert_eq!(mode(&[2, 7, 7, 2, 1]), Some(2));
        assert_eq!(mode(&[4]), Some(4));
        assert_eq!(mode(&[]), None);
    }
}
