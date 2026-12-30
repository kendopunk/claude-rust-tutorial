//! # Answer 2.8: Fixed-size 2D arrays
//!
//! ## Why
//!
//! Arrays live inline, have their length in the type and are `Copy` when their elements are.
//! Chapter 11 generalizes this to any size with const generics.

fn transpose(m: [[i32; 3]; 2]) -> [[i32; 2]; 3] {
    let mut out = [[0; 2]; 3];
    for (r, row) in m.iter().enumerate() {
        for (c, &value) in row.iter().enumerate() {
            out[c][r] = value;
        }
    }
    out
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
