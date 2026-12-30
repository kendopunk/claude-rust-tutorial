//! # Answer 10.2: Collecting into a Result
//!
//! ## Why
//!
//! `Sum` is implemented for `Result<T, E>` as is `FromIterator`, so `.sum()` can produce a
//! `Result` directly and stops at the first error.

use std::num::ParseIntError;

fn total(text: &str) -> Result<i32, ParseIntError> {
    text.split(',').map(|n| n.trim().parse::<i32>()).sum()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals() {
        assert_eq!(total("1, 2,3"), Ok(6));
        assert!(total("1,two,3").is_err());
    }
}
