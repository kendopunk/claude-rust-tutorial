//! # 5.4: Two mutable borrows of one slice
//!
//! **Implement: replace each `todo!()`**
//!
//! Swap the first half of a slice with the second half, element by element. If the length is
//! odd, the middle element stays put. Hold a `&mut` to each half at the same time.
//!
//! ## Hints
//!
//! 1. The borrow checker can't tell `v[i]` and `v[j]` apart. A slice method can split it for
//!    you.
//! 2. Where does the second half start when the length is odd?
//!
//! Check: `cargo ex 5 4`   Run `main`: `cargo ex run 5 4`

fn swap_halves(v: &mut [i32]) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps() {
        let mut even = [1, 2, 3, 4];
        swap_halves(&mut even);
        assert_eq!(even, [3, 4, 1, 2]);
        let mut odd = [1, 2, 9, 3, 4];
        swap_halves(&mut odd);
        assert_eq!(odd, [3, 4, 9, 1, 2]);
        swap_halves(&mut []);
    }
}
