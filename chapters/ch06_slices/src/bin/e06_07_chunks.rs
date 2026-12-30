//! # 6.7: Fixed-size batches
//!
//! **Implement: replace each `todo!()`**
//!
//! `batch_totals` sums each batch of `size` values, including a shorter final batch.
//! `parse_pixels` turns raw bytes into RGB triples, or returns `None` if the length isn't a
//! multiple of three.
//!
//! ## Hints
//!
//! 1. Compare `chunks` with `chunks_exact`, which can also report what's left over.
//!
//! Check: `cargo ex 6 7`   Run `main`: `cargo ex run 6 7`

fn batch_totals(values: &[u32], size: usize) -> Vec<u32> {
    todo!()
}

fn parse_pixels(bytes: &[u8]) -> Option<Vec<(u8, u8, u8)>> {
    todo!()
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
