//! # 1.12: Recursion
//!
//! **Implement: replace each `todo!()`**
//!
//! Compute `base^exp` recursively in O(log exp) multiplications (exponentiation by squaring).
//! Don't use `pow`.
//!
//! ## Hints
//!
//! 1. What is x^10 in terms of x^5? And x^11?
//! 2. Compute the half power once and store it; calling recursively twice defeats the purpose.
//!
//! Check: `cargo ex 1 12`   Run `main`: `cargo ex run 1 12`

fn power(base: u64, exp: u32) -> u64 {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(power(2, 10), 1024);
        assert_eq!(power(3, 5), 243);
        assert_eq!(power(9, 0), 1);
    }
    #[test]
    fn huge_exponent_is_fast() {
        assert_eq!(power(1, u32::MAX), 1);
    }
}
