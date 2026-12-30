//! # 1.10: Functions as values
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement `apply_n`, which applies `f` to `start` exactly `n` times, and `pick`, which
//! returns the function for an operator character (`'+'` is `inc`, `'*'` is `double`, anything
//! else is `None`).
//!
//! ## Hints
//!
//! 1. The type `fn(i32) -> i32` can be passed, returned and stored like any other `Copy` value.
//! 2. In `pick`, name the functions without calling them.
//!
//! Check: `cargo ex 1 10`   Run `main`: `cargo ex run 1 10`

fn inc(x: i32) -> i32 {
    x + 1
}

fn double(x: i32) -> i32 {
    x * 2
}

fn apply_n(f: fn(i32) -> i32, n: usize, start: i32) -> i32 {
    todo!()
}

fn pick(op: char) -> Option<fn(i32) -> i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies() {
        assert_eq!(apply_n(double, 5, 1), 32);
        assert_eq!(apply_n(inc, 0, 7), 7);
    }
    #[test]
    fn picks() {
        assert_eq!(pick('+').unwrap()(1), 2);
        assert_eq!(apply_n(pick('*').unwrap(), 2, 3), 12);
        assert!(pick('?').is_none());
    }
}
