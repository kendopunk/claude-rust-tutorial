//! # 10.14: Bugs panic, bad input doesn't
//!
//! **Implement: replace each `todo!()`**
//!
//! `average` treats empty input as an expected condition: return `None`. `percentile` documents
//! a contract, and violating it is a bug in the caller: panic with a message containing `"p
//! must be in 0..=100"` or `"empty"`.
//!
//! ## Hints
//!
//! 1. `assert!` accepts a format message.
//! 2. Nearest-rank percentile: index = round(p / 100 * (len - 1)).
//!
//! Check: `cargo ex 10 14`   Run `main`: `cargo ex run 10 14`

fn average(values: &[f64]) -> Option<f64> {
    todo!()
}

/// Nearest-rank percentile of `sorted`.
///
/// # Panics
///
/// If `sorted` is empty, or `p` isn't in `0..=100`.
fn percentile(sorted: &[i32], p: u32) -> i32 {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        assert_eq!(average(&[1.0, 2.0]), Some(1.5));
        assert_eq!(average(&[]), None);
    }
    #[test]
    fn percentiles() {
        let v = [10, 20, 30, 40, 50];
        assert_eq!(
            [0, 50, 90, 100].map(|p| percentile(&v, p)),
            [10, 30, 50, 50]
        );
    }
    #[test]
    #[should_panic(expected = "p must be in 0..=100")]
    fn out_of_range() {
        percentile(&[1], 101);
    }
    #[test]
    #[should_panic(expected = "empty")]
    fn empty() {
        percentile(&[], 50);
    }
}
