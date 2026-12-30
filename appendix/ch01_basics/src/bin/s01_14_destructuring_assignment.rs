//! # Answer 1.14: Returning and reassigning tuples
//!
//! ## Why
//!
//! Destructuring assignment, `(a, b) = (b, a + b)`, evaluates the whole right side first, so no
//! temporary is needed. `min_max` uses `?` to leave early on an empty slice.

fn min_max(values: &[i32]) -> Option<(i32, i32)> {
    let first = *values.first()?;
    let (mut lo, mut hi) = (first, first);
    for &v in values {
        (lo, hi) = (lo.min(v), hi.max(v));
    }
    Some((lo, hi))
}

fn fib(n: u32) -> u64 {
    let (mut a, mut b) = (0, 1);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_and_max() {
        assert_eq!(min_max(&[3, -1, 9, 4]), Some((-1, 9)));
        assert_eq!(min_max(&[]), None);
    }
    #[test]
    fn fibonacci() {
        assert_eq!(
            (fib(0), fib(1), fib(10), fib(90)),
            (0, 1, 55, 2880067194370816120)
        );
    }
}
