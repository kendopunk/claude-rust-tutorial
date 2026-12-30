//! # Answer 9.13: What can be a key?
//!
//! ## Why
//!
//! `f64` has no `Eq` because NaN != NaN, so hash maps can't rely on it. Rounding to a
//! fixed-point integer gives well-defined equality. `get<Q>(&Q) where String: Borrow<Q>` is
//! what allows a `&str` query.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Reading {
    tenths: i32,
}

impl Reading {
    fn new(celsius: f64) -> Self {
        Reading {
            tenths: (celsius * 10.0).round() as i32,
        }
    }
}

fn histogram(values: &[f64]) -> HashMap<Reading, usize> {
    let mut counts = HashMap::new();
    for &v in values {
        *counts.entry(Reading::new(v)).or_insert(0) += 1;
    }
    counts
}

fn lookup(ages: &HashMap<String, u32>, name: &str) -> Option<u32> {
    ages.get(name).copied()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_readings() {
        let h = histogram(&[20.1, 20.10000001, 20.2]);
        assert_eq!(h.len(), 2);
        assert_eq!(h[&Reading::new(20.1)], 2);
    }
    #[test]
    fn looks_up() {
        assert_eq!(
            lookup(&HashMap::from([("al".to_string(), 30)]), "al"),
            Some(30)
        );
    }
}
