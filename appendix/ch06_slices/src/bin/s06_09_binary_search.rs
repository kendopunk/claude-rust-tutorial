//! # Answer 6.9: Searching sorted data
//!
//! ## Why
//!
//! `binary_search` returns `Err(i)` where `i` is the position that keeps the order.
//! `partition_point` is a binary search on a predicate, and it's more dependable with
//! duplicates, for which `binary_search` may return any match.

fn insert_sorted(v: &mut Vec<i32>, value: i32) -> bool {
    match v.binary_search(&value) {
        Ok(_) => false,
        Err(i) => {
            v.insert(i, value);
            true
        }
    }
}

fn count_below(sorted: &[i32], limit: i32) -> usize {
    sorted.partition_point(|&x| x < limit)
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
