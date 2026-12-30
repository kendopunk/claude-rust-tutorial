//! # 11.10: Const generics
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement matrix transposition and multiplication for any dimensions. Mismatched dimensions
//! must be compile errors.
//!
//! ## Hints
//!
//! 1. An RxC matrix times a CxK matrix gives RxK. The shared dimension uses the same parameter.
//! 2. `[[0; K]; R]` works with const parameters.
//!
//! Check: `cargo ex 11 10`   Run `main`: `cargo ex run 11 10`

#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn transpose(&self) -> Matrix<C, R> {
        todo!()
    }

    fn mul<const K: usize>(&self, other: &Matrix<C, K>) -> Matrix<R, K> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transposes() {
        assert_eq!(Matrix([[1, 2, 3]]).transpose(), Matrix([[1], [2], [3]]));
    }
    #[test]
    fn multiplies() {
        let a = Matrix([[1, 2, 3], [4, 5, 6]]);
        assert_eq!(a.mul(&a.transpose()), Matrix([[14, 32], [32, 77]]));
    }
}
