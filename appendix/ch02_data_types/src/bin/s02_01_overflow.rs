//! # Answer 2.1: Choosing an overflow policy
//!
//! ## Why
//!
//! The explicit method families behave identically in debug and release and document your
//! intent. There's also `overflowing_*`, which returns the wrapped value plus a flag.

fn add_score(score: u8, points: u8) -> u8 {
    score.saturating_add(points)
}

fn add_checked(a: i32, b: i32) -> Option<i32> {
    a.checked_add(b)
}

fn hash_step(hash: u32, byte: u8) -> u32 {
    hash.wrapping_mul(31).wrapping_add(byte as u32)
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
