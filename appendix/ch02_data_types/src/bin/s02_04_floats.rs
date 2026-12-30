//! # Answer 2.4: Comparing and sorting floats
//!
//! ## Why
//!
//! NaN isn't equal to itself, so floats have no total order through the operators and `sort()`
//! won't compile. `f64::total_cmp` implements the IEEE 754 total order, where positive NaN
//! sorts after infinity.

fn approx_eq(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

fn sorted(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    values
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
