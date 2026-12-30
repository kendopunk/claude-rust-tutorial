//! # Answer 6.13: The best contiguous run
//!
//! ## Why
//!
//! If the running sum is negative it can only hurt what follows, so start again at the current
//! index. Keeping indices rather than slices keeps the loop simple.

fn max_subslice(v: &[i64]) -> &[i64] {
    let (mut best_sum, mut best) = (i64::MIN, 0..0);
    let (mut sum, mut start) = (0, 0);
    for (i, &x) in v.iter().enumerate() {
        if sum < 0 {
            (sum, start) = (0, i);
        }
        sum += x;
        if sum > best_sum {
            (best_sum, best) = (sum, start..i + 1);
        }
    }
    &v[best]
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
