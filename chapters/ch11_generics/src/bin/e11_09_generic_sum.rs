//! # 11.9: Bounds with associated types
//!
//! **Implement: replace each `todo!()`**
//!
//! Write a `dot` product that works for any numeric type using standard traits only. Return
//! `T::default()` for empty input. If the lengths differ, ignore the surplus.
//!
//! ## Hints
//!
//! 1. Multiplying two `T`s gives `<T as Mul>::Output`. How do you demand that this is `T`
//!    again?
//! 2. Bounds can constrain associated types: `Trait<Assoc = Type>`.
//!
//! Check: `cargo ex 11 9`   Run `main`: `cargo ex run 11 9`

use std::ops::{Add, Mul};

// Add the bounds you need.
fn dot<T: Default>(a: &[T], b: &[T]) -> T {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn products() {
        assert_eq!(dot(&[1, 2, 3], &[4, 5, 6]), 32);
        assert_eq!(dot(&[0.5, 2.0], &[2.0, 0.25, 9.0]), 1.5);
        assert_eq!(dot::<u8>(&[], &[]), 0);
    }
}
