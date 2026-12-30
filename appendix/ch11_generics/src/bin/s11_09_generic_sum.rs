//! # Answer 11.9: Bounds with associated types
//!
//! ## Why
//!
//! `Mul<Output = T>` pins the result type. `Copy` allows using the elements through references.
//! The `num-traits` crate offers ready-made numeric traits.

use std::ops::{Add, Mul};

fn dot<T>(a: &[T], b: &[T]) -> T
where
    T: Copy + Default + Add<Output = T> + Mul<Output = T>,
{
    a.iter()
        .zip(b)
        .fold(T::default(), |sum, (&x, &y)| sum + x * y)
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
