//! # 2.12: Remainders of negative numbers
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `hour_after` should handle negative offsets on a 24-hour clock, but it sometimes returns a
//! negative hour. Find out why and fix it.
//!
//! ## Hints
//!
//! 1. Evaluate `-1 % 24` in Rust. It isn't what a mathematician or a Python programmer expects.
//! 2. The integer types have a method for the other kind of remainder.
//!
//! Check: `cargo ex 2 12`   Run `main`: `cargo ex run 2 12`

/// The hour (0..=23) that is `offset` hours after `hour`.
fn hour_after(hour: i32, offset: i32) -> i32 {
    (hour + offset) % 24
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
