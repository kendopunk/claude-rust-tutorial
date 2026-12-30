//! # 5.8: Returning a mutable reference
//!
//! **Implement: replace each `todo!()`**
//!
//! Return a mutable reference to the largest element so the caller can change it. On ties,
//! return the last one.
//!
//! ## Hints
//!
//! 1. The return type borrows from the slice, and elision already handles the lifetime.
//! 2. `iter_mut` yields `&mut i32`, which can be compared like any other value.
//!
//! Check: `cargo ex 5 8`   Run `main`: `cargo ex run 5 8`

fn largest_mut(v: &mut [i32]) -> Option<&mut i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifies_in_place() {
        let mut v = [4, 9, 2, 9];
        *largest_mut(&mut v).unwrap() = 0;
        assert_eq!(v, [4, 9, 2, 0]);
        assert!(largest_mut(&mut []).is_none());
    }
}
