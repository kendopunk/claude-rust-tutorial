//! # 6.9: Searching sorted data
//!
//! **Implement: replace each `todo!()`**
//!
//! `insert_sorted` inserts `value` into a sorted vector, keeping it sorted and skipping
//! duplicates. It returns whether it inserted. `count_below` counts the elements less than
//! `limit` in O(log n).
//!
//! ## Hints
//!
//! 1. What information is in the `Err` returned by `binary_search`?
//! 2. `partition_point` finds where a predicate switches from true to false.
//!
//! Check: `cargo ex 6 9`   Run `main`: `cargo ex run 6 9`

fn insert_sorted(v: &mut Vec<i32>, value: i32) -> bool {
    todo!()
}

fn count_below(sorted: &[i32], limit: i32) -> usize {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts() {
        let mut v = vec![1, 3, 5];
        assert!(insert_sorted(&mut v, 4));
        assert!(insert_sorted(&mut v, 9));
        assert!(!insert_sorted(&mut v, 3));
        assert_eq!(v, [1, 3, 4, 5, 9]);
    }
    #[test]
    fn counts() {
        assert_eq!(count_below(&[1, 2, 2, 2, 7], 2), 1);
        assert_eq!(count_below(&[1, 2, 2, 2, 7], 3), 4);
        assert_eq!(count_below(&[], 3), 0);
    }
}
