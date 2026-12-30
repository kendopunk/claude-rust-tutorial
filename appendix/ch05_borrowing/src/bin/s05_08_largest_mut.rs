//! # Answer 5.8: Returning a mutable reference
//!
//! ## Why
//!
//! `iter_mut().max()` works because `&mut T: Ord` when `T: Ord`, and `max` returns the last
//! maximum. While the returned reference is alive, the whole slice stays mutably borrowed.

fn largest_mut(v: &mut [i32]) -> Option<&mut i32> {
    v.iter_mut().max()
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
