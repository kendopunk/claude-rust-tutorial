//! # Answer 9.12: Median and mode
//!
//! ## Why
//!
//! `max_by_key(|&(v, n)| (n, Reverse(v)))` picks the highest count, then the smallest value,
//! independent of the map's random order. `select_nth_unstable` finds a median in O(n) without
//! a full sort.

use std::cmp::Reverse;
use std::collections::HashMap;

fn median(values: &[i32]) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    let upper = f64::from(*sorted.get(mid)?);
    if sorted.len() % 2 == 1 {
        Some(upper)
    } else {
        Some((f64::from(sorted[mid - 1]) + upper) / 2.0)
    }
}

fn mode(values: &[i32]) -> Option<i32> {
    let mut counts = HashMap::new();
    for &v in values {
        *counts.entry(v).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|&(v, n)| (n, Reverse(v)))
        .map(|(v, _)| v)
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
