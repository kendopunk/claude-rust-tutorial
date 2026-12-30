//! # 7.10: Operator overloading
//!
//! **Fix it: this file does not compile yet**
//!
//! Implement `+`, unary `-`, `* f64` and `+=` for `Vec2`, and also `f64 * Vec2`.
//!
//! ## Hints
//!
//! 1. Each operator is a trait in `std::ops`, with the result as the associated type `Output`.
//! 2. Which type is the `Self` of `2.0 * v`?
//!
//! Check: `cargo ex 7 10`   Run `main`: `cargo ex run 7 10`

use std::ops::{Add, AddAssign, Mul, Neg};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec2 {
    x: f64,
    y: f64,
}

// Write the five impls here.

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators() {
        let (a, b) = (Vec2 { x: 1.0, y: 2.0 }, Vec2 { x: 3.0, y: -1.0 });
        assert_eq!(a + b, Vec2 { x: 4.0, y: 1.0 });
        assert_eq!(-a, Vec2 { x: -1.0, y: -2.0 });
        assert_eq!(a * 2.0, 2.0 * a);
        let mut c = a;
        c += b;
        assert_eq!(c, a + b);
    }
}
