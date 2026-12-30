//! # 6.13: The best contiguous run
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the non-empty contiguous subslice with the largest sum, in O(n) (Kadane's algorithm),
//! or an empty slice for empty input. Return the subslice itself, not only the sum.
//!
//! ## Hints
//!
//! 1. While scanning, track the start index of the current run. When is it better to start
//!    afresh?
//! 2. Track the best range as a pair of indices and slice once at the end.
//!
//! Check: `cargo ex 6 13`   Run `main`: `cargo ex run 6 13`

fn max_subslice(v: &[i64]) -> &[i64] {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_run() {
        assert_eq!(
            max_subslice(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]),
            [4, -1, 2, 1]
        );
        assert_eq!(max_subslice(&[-3, -1, -2]), [-1]);
        assert_eq!(max_subslice(&[5]), [5]);
        assert!(max_subslice(&[]).is_empty());
    }
}
