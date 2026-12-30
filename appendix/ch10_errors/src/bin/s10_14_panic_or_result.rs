//! # Answer 10.14: Bugs panic, bad input doesn't
//!
//! ## Why
//!
//! Rule of thumb: return `Result` or `Option` when the caller can't rule the failure out
//! beforehand (I/O, user input), and panic when a documented precondition is violated. Document
//! panics in a `# Panics` section.

fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

/// Nearest-rank percentile of `sorted`.
///
/// # Panics
///
/// If `sorted` is empty, or `p` isn't in `0..=100`.
fn percentile(sorted: &[i32], p: u32) -> i32 {
    assert!(!sorted.is_empty(), "percentile of an empty slice");
    assert!(p <= 100, "p must be in 0..=100, got {p}");
    let rank = f64::from(p) / 100.0 * (sorted.len() - 1) as f64;
    sorted[rank.round() as usize]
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
