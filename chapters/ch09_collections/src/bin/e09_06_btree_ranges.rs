//! # 9.6: Range queries with BTreeMap
//!
//! **Implement: replace each `todo!()`**
//!
//! `prices` maps a day number to the price that applies *from* that day on. Find the price in
//! effect on a given day, and the average of the entries within an inclusive range of days.
//!
//! ## Hints
//!
//! 1. `BTreeMap::range` accepts any range of keys, including `..=day`.
//! 2. Its iterator is double-ended.
//!
//! Check: `cargo ex 9 6`   Run `main`: `cargo ex run 9 6`

use std::collections::BTreeMap;

fn price_on(prices: &BTreeMap<u32, f64>, day: u32) -> Option<f64> {
    todo!()
}

/// Assume `from <= to`. `None` if there are no entries in the range.
fn average_between(prices: &BTreeMap<u32, f64>, from: u32, to: u32) -> Option<f64> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries() {
        let p = BTreeMap::from([(10, 1.0), (20, 2.0), (30, 6.0)]);
        assert_eq!(price_on(&p, 9), None);
        assert_eq!(price_on(&p, 10), Some(1.0));
        assert_eq!(price_on(&p, 29), Some(2.0));
        assert_eq!(price_on(&p, 999), Some(6.0));
        assert_eq!(average_between(&p, 15, 30), Some(4.0));
        assert_eq!(average_between(&p, 11, 19), None);
    }
}
