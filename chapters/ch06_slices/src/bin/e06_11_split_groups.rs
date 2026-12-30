//! # 6.11: Splitting on a separator
//!
//! **Implement: replace each `todo!()`**
//!
//! Zeros separate groups of numbers. Return the group with the largest sum as a subslice, or
//! `None` if there are no non-empty groups. On ties, return the *first* such group.
//!
//! ## Hints
//!
//! 1. Slices have a `split` that takes a predicate, just as strings do.
//! 2. Check which element `max_by_key` returns when several are equal.
//!
//! Check: `cargo ex 6 11`   Run `main`: `cargo ex run 6 11`

fn best_group(values: &[u32]) -> Option<&[u32]> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_best() {
        assert_eq!(best_group(&[1, 2, 0, 9, 0, 0, 4, 4]), Some(&[9][..]));
        assert_eq!(best_group(&[5, 0, 2, 3, 0]), Some(&[5][..]));
        assert_eq!(best_group(&[0, 0]), None);
        assert_eq!(best_group(&[]), None);
    }
}
