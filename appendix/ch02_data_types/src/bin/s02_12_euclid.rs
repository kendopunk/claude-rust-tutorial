//! # Answer 2.12: Remainders of negative numbers
//!
//! ## Why
//!
//! `%` is a *remainder* that takes the sign of the left operand, so `-1 % 24 == -1`.
//! `rem_euclid` always gives a result in `0..24` here.

/// The hour (0..=23) that is `offset` hours after `hour`.
fn hour_after(hour: i32, offset: i32) -> i32 {
    (hour + offset).rem_euclid(24)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards() {
        assert_eq!(hour_after(22, 5), 3);
    }
    #[test]
    fn backwards() {
        assert_eq!(hour_after(1, -2), 23);
        assert_eq!(hour_after(0, -24), 0);
        assert_eq!(hour_after(5, -50), 3);
    }
}
