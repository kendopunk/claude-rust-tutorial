//! # 9.13: What can be a key?
//!
//! **Fix it: this file does not compile yet**
//!
//! Two problems: `Reading` can't be used as a key because of its `f64`, and `lookup` allocates
//! a `String` just to query a map. Fix the key by storing tenths of a degree as an integer, and
//! fix `lookup` by passing the `&str` directly.
//!
//! ## Hints
//!
//! 1. Which value makes floats unsuitable for `Eq`?
//! 2. `HashMap<String, V>::get` accepts any borrowed form of the key.
//!
//! Check: `cargo ex 9 13`   Run `main`: `cargo ex run 9 13`

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Reading {
    celsius: f64,
}

impl Reading {
    fn new(celsius: f64) -> Self {
        Reading { celsius }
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
    ages.get(name.to_string()).copied()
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
