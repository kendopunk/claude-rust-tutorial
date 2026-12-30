//! # Answer 6.7: Fixed-size batches
//!
//! ## Why
//!
//! `chunks` includes the short tail, while `chunks_exact` puts it in `.remainder()`. As
//! `chunks_exact` guarantees each length, the optimizer can usually drop the bounds checks.

fn batch_totals(values: &[u32], size: usize) -> Vec<u32> {
    values
        .chunks(size)
        .map(|batch| batch.iter().sum())
        .collect()
}

fn parse_pixels(bytes: &[u8]) -> Option<Vec<(u8, u8, u8)>> {
    let chunks = bytes.chunks_exact(3);
    if !chunks.remainder().is_empty() {
        return None;
    }
    Some(chunks.map(|p| (p[0], p[1], p[2])).collect())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batches() {
        assert_eq!(batch_totals(&[1, 2, 3, 4, 5], 2), [3, 7, 5]);
        assert!(batch_totals(&[], 2).is_empty());
    }
    #[test]
    fn pixels() {
        assert_eq!(
            parse_pixels(&[1, 2, 3, 4, 5, 6]),
            Some(vec![(1, 2, 3), (4, 5, 6)])
        );
        assert_eq!(parse_pixels(&[1, 2, 3, 4]), None);
    }
}
