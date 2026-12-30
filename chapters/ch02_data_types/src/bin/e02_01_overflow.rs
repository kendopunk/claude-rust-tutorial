//! # 2.1: Choosing an overflow policy
//!
//! **Implement: replace each `todo!()`**
//!
//! `+` on integers panics on overflow in debug builds and wraps in release builds. Pick an
//! explicit policy for each function instead:
//! - `add_score`: stick at the maximum
//! - `add_checked`: `None` on overflow
//! - `hash_step`: `hash * 31 + byte`, wrapping around
//!
//! ## Hints
//!
//! 1. Look at the integer methods starting with `saturating_`, `checked_` and `wrapping_`.
//! 2. In `hash_step`, both operations can overflow.
//!
//! Check: `cargo ex 2 1`   Run `main`: `cargo ex run 2 1`

fn add_score(score: u8, points: u8) -> u8 {
    todo!()
}

fn add_checked(a: i32, b: i32) -> Option<i32> {
    todo!()
}

fn hash_step(hash: u32, byte: u8) -> u32 {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturates() {
        assert_eq!(add_score(250, 10), 255);
        assert_eq!(add_score(1, 2), 3);
    }
    #[test]
    fn checks() {
        assert_eq!(add_checked(i32::MAX, 1), None);
        assert_eq!(add_checked(2, 3), Some(5));
    }
    #[test]
    fn wraps() {
        assert_eq!(hash_step(u32::MAX, 1), 4294967266);
        assert_eq!(hash_step(0, 97), 97);
    }
}
