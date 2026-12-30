//! # 13.15: Grouping neighbors and finding extremes
//!
//! **Implement: replace each `todo!()`**
//!
//! Given daily temperatures, return the longest strictly rising streak as a slice (the first
//! one on a tie). `warmest` returns the index of the highest temperature, ignoring NaN.
//!
//! ## Hints
//!
//! 1. Slices have `chunk_by`, whose closure compares neighbors.
//! 2. `max_by_key` keeps the *last* of equal elements. `f64::total_cmp` compares floats.
//!
//! Check: `cargo ex 13 15`   Run `main`: `cargo ex run 13 15`

fn longest_rise(temps: &[f64]) -> &[f64] {
    todo!()
}

fn warmest(temps: &[f64]) -> Option<usize> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rises() {
        assert_eq!(
            longest_rise(&[3.0, 1.0, 2.0, 5.0, 5.0, 6.0, 7.0]),
            [1.0, 2.0, 5.0]
        );
        assert_eq!(longest_rise(&[2.0, 1.0]), [2.0]);
        assert!(longest_rise(&[]).is_empty());
    }
    #[test]
    fn finds_warmest() {
        assert_eq!(warmest(&[1.0, 9.5, f64::NAN, 3.0]), Some(1));
        assert_eq!(warmest(&[f64::NAN]), None);
    }
}
