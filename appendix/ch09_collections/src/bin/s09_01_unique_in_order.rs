//! # Answer 9.1: Removing duplicates, keeping order
//!
//! ## Why
//!
//! `insert` returns `true` if the value is new, which makes it a perfect filter predicate. The
//! closure mutates `seen`, and `filter` accepts `FnMut`.

use std::collections::HashSet;

fn unique(values: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    values.iter().copied().filter(|&v| seen.insert(v)).collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_order() {
        assert_eq!(unique(&[3, 1, 3, 2, 1]), [3, 1, 2]);
        assert!(unique(&[]).is_empty());
    }
}
