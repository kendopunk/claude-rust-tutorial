//! # Answer 11.10: Const generics
//!
//! ## Why
//!
//! The dimensions are part of the type, so `mul` can't be called with an incompatible matrix.
//! The compiler generates one version per combination used.

#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn transpose(&self) -> Matrix<C, R> {
        let mut out = [[0; R]; C];
        for r in 0..R {
            for c in 0..C {
                out[c][r] = self.0[r][c];
            }
        }
        Matrix(out)
    }

    fn mul<const K: usize>(&self, other: &Matrix<C, K>) -> Matrix<R, K> {
        let mut out = [[0; K]; R];
        for r in 0..R {
            for k in 0..K {
                out[r][k] = (0..C).map(|c| self.0[r][c] * other.0[c][k]).sum();
            }
        }
        Matrix(out)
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
