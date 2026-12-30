//! # Answer 5.4: Two mutable borrows of one slice
//!
//! ## Why
//!
//! `split_at_mut` returns two non-overlapping `&mut` slices, using `unsafe` internally with a
//! safe interface. `iter_mut().zip(...)` plus `mem::swap`, or `swap_with_slice`, then does the
//! exchange.

fn swap_halves(v: &mut [i32]) {
    let half = v.len() / 2;
    let start = v.len() - half;
    let (left, right) = v.split_at_mut(start);
    left[..half].swap_with_slice(right);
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
