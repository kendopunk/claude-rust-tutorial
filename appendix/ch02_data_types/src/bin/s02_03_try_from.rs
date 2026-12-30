//! # Answer 2.3: Narrowing without data loss
//!
//! ## Why
//!
//! `u8::try_from(v)` checks the range for you. `map_err` swaps the opaque `TryFromIntError` for
//! the offending value, and collecting into `Result<Vec<_>, _>` stops at the first error.

fn to_bytes(values: &[i64]) -> Result<Vec<u8>, i64> {
    values
        .iter()
        .map(|&v| u8::try_from(v).map_err(|_| v))
        .collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits() {
        assert_eq!(to_bytes(&[0, 7, 255]), Ok(vec![0, 7, 255]));
    }
    #[test]
    fn reports_first_misfit() {
        assert_eq!(to_bytes(&[1, 256, -1]), Err(256));
        assert_eq!(to_bytes(&[-1]), Err(-1));
    }
}
