//! # Answer 6.6: Overlapping windows
//!
//! ## Why
//!
//! The sums a+b+c and b+c+d share b+c, so comparing d with a suffices: use windows of 4.
//! Computing the sums and then using `windows(2)` on them is equally correct.

fn rising_sums(readings: &[u32]) -> usize {
    readings.windows(4).filter(|w| w[3] > w[0]).count()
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
