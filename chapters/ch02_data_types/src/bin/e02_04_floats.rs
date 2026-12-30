//! # 2.4: Comparing and sorting floats
//!
//! **Implement: replace each `todo!()`**
//!
//! `approx_eq` compares two floats within `tolerance`. `sorted` returns the values in ascending
//! order, and must not panic when a NaN is present (NaN goes last).
//!
//! ## Hints
//!
//! 1. `f64` implements `PartialOrd` but not `Ord`. Which value is to blame?
//! 2. There is a method on `f64` that provides a total ordering.
//!
//! Check: `cargo ex 2 4`   Run `main`: `cargo ex run 2 4`

fn approx_eq(a: f64, b: f64, tolerance: f64) -> bool {
    todo!()
}

fn sorted(mut values: Vec<f64>) -> Vec<f64> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approximate() {
        assert!(0.1 + 0.2 != 0.3);
        assert!(approx_eq(0.1 + 0.2, 0.3, 1e-9));
        assert!(!approx_eq(1.0, 1.1, 0.01));
    }
    #[test]
    fn sorts_with_nan() {
        let v = sorted(vec![2.5, f64::NAN, -1.0, 0.0]);
        assert_eq!(v[..3], [-1.0, 0.0, 2.5]);
        assert!(v[3].is_nan());
    }
}
