//! # 2.8: Fixed-size 2D arrays
//!
//! **Implement: replace each `todo!()`**
//!
//! Transpose a 2x3 matrix into a 3x2 one. The sizes are part of the types, so a wrong dimension
//! is a compile error.
//!
//! ## Hints
//!
//! 1. `[[i32; 3]; 2]` reads inside out: 2 rows of 3.
//! 2. Start from a zeroed array of the output type and fill it in.
//!
//! Check: `cargo ex 2 8`   Run `main`: `cargo ex run 2 8`

fn transpose(m: [[i32; 3]; 2]) -> [[i32; 2]; 3] {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transposes() {
        assert_eq!(transpose([[1, 2, 3], [4, 5, 6]]), [[1, 4], [2, 5], [3, 6]]);
    }
}
