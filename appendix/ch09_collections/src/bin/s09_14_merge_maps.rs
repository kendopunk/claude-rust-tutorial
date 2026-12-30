//! # Answer 9.14: Merging nested maps
//!
//! ## Why
//!
//! Since `from` is owned, its keys can move straight into `entry`. Outer and inner lookups use
//! the same entry pattern, one level apart.

use std::collections::HashMap;

type Sales = HashMap<String, HashMap<String, u32>>;

fn merge(into: &mut Sales, from: Sales) {
    for (city, products) in from {
        let target = into.entry(city).or_default();
        for (product, units) in products {
            *target.entry(product).or_default() += units;
        }
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sales(rows: &[(&str, &str, u32)]) -> Sales {
        let mut s = Sales::new();
        for (c, p, n) in rows {
            s.entry(c.to_string())
                .or_default()
                .insert(p.to_string(), *n);
        }
        s
    }
    #[test]
    fn merges() {
        let mut a = sales(&[("rome", "tea", 1), ("rome", "rice", 2)]);
        merge(&mut a, sales(&[("rome", "tea", 10), ("oslo", "tea", 5)]));
        assert_eq!(
            a,
            sales(&[("rome", "tea", 11), ("rome", "rice", 2), ("oslo", "tea", 5)])
        );
    }
}
