//! # 1.14: Returning and reassigning tuples
//!
//! **Implement: replace each `todo!()`**
//!
//! `min_max` returns the smallest and largest value, or `None` for an empty slice. `fib`
//! returns the n-th Fibonacci number (`fib(0) == 0`, `fib(1) == 1`) iteratively, updating two
//! variables at once with no temporary variable.
//!
//! ## Hints
//!
//! 1. Tuples can appear on the left of a plain `=`, not only in `let`.
//! 2. The right-hand side is fully evaluated before anything is assigned.
//!
//! Check: `cargo ex 1 14`   Run `main`: `cargo ex run 1 14`

fn min_max(values: &[i32]) -> Option<(i32, i32)> {
    todo!()
}

fn fib(n: u32) -> u64 {
    todo!()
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
