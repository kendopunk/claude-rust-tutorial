//! # 6.6: Overlapping windows
//!
//! **Implement: replace each `todo!()`**
//!
//! Count how often a three-reading sum is larger than the three-reading sum just before it.
//!
//! ## Hints
//!
//! 1. `windows(n)` slides by one element.
//! 2. Two neighboring sums of three share two readings, so what do you really need to compare?
//!
//! Check: `cargo ex 6 6`   Run `main`: `cargo ex run 6 6`

fn rising_sums(readings: &[u32]) -> usize {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(
            rising_sums(&[199, 200, 208, 210, 200, 207, 240, 269, 260, 263]),
            5
        );
        assert_eq!(rising_sums(&[1, 2, 3]), 0);
        assert_eq!(rising_sums(&[]), 0);
    }
}
