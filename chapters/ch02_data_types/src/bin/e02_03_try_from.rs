//! # 2.3: Narrowing without data loss
//!
//! **Implement: replace each `todo!()`**
//!
//! Convert each `i64` to `u8`. Return the converted values, or the first value that doesn't fit
//! as the error. Don't use `as`, and don't compare against 0 or 255 yourself.
//!
//! ## Hints
//!
//! 1. Lossless conversions use `From`. What is the fallible counterpart called?
//! 2. The standard conversion error doesn't carry the value, so replace it with your own.
//!
//! Check: `cargo ex 2 3`   Run `main`: `cargo ex run 2 3`

fn to_bytes(values: &[i64]) -> Result<Vec<u8>, i64> {
    todo!()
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
