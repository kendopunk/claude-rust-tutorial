//! # 9.14: Merging nested maps
//!
//! **Implement: replace each `todo!()`**
//!
//! Merge `from` into `into`, adding up counts for keys that exist in both. The maps are nested:
//! city -> product -> units. Move keys rather than cloning them.
//!
//! ## Hints
//!
//! 1. Consume `from` with nested `for` loops.
//! 2. `or_default()` on the outer map gives you a `&mut` to the inner one.
//!
//! Check: `cargo ex 9 14`   Run `main`: `cargo ex run 9 14`

use std::collections::HashMap;

type Sales = HashMap<String, HashMap<String, u32>>;

fn merge(into: &mut Sales, from: Sales) {
    todo!()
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
