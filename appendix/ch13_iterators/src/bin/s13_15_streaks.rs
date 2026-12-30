//! # Answer 13.15: Grouping neighbors and finding extremes
//!
//! ## Why
//!
//! `chunk_by(|a, b| a < b)` cuts wherever the condition fails. Reversing the iterator makes
//! `max_by_key` return the first maximum. For floats, `max_by` with `total_cmp` avoids
//! `partial_cmp().unwrap()`, but NaN must be filtered since it sorts highest.

fn longest_rise(temps: &[f64]) -> &[f64] {
    temps
        .chunk_by(|a, b| a < b)
        .rev()
        .max_by_key(|streak| streak.len())
        .unwrap_or_default()
}

fn warmest(temps: &[f64]) -> Option<usize> {
    temps
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.is_nan())
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(i, _)| i)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rises() {
        assert_eq!(
            longest_rise(&[3.0, 1.0, 2.0, 5.0, 5.0, 6.0, 7.0]),
            [1.0, 2.0, 5.0]
        );
        assert_eq!(longest_rise(&[2.0, 1.0]), [2.0]);
        assert!(longest_rise(&[]).is_empty());
    }
    #[test]
    fn finds_warmest() {
        assert_eq!(warmest(&[1.0, 9.5, f64::NAN, 3.0]), Some(1));
        assert_eq!(warmest(&[f64::NAN]), None);
    }
}
