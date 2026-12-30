//! # Answer 9.6: Range queries with BTreeMap
//!
//! ## Why
//!
//! `range(..=day).next_back()` is the "greatest key <= day" query, O(log n), which a `HashMap`
//! can't answer without a full scan. Note that `range(a..=b)` panics if a > b.

use std::collections::BTreeMap;

fn price_on(prices: &BTreeMap<u32, f64>, day: u32) -> Option<f64> {
    prices.range(..=day).next_back().map(|(_, &price)| price)
}

/// Assume `from <= to`. `None` if there are no entries in the range.
fn average_between(prices: &BTreeMap<u32, f64>, from: u32, to: u32) -> Option<f64> {
    let (mut sum, mut count) = (0.0, 0);
    for (_, price) in prices.range(from..=to) {
        sum += price;
        count += 1;
    }
    (count > 0).then(|| sum / count as f64)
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
