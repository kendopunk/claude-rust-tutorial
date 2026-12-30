//! # 10.2: Collecting into a Result
//!
//! **Implement: replace each `todo!()`**
//!
//! Sum all the comma-separated numbers. Any bad number should fail the whole operation. No
//! explicit loop.
//!
//! ## Hints
//!
//! 1. An iterator of `Result<T, E>` can be collected into a `Result<Vec<T>, E>`.
//! 2. Can you skip the intermediate vector? What else can consume an iterator of `Result`s?
//!
//! Check: `cargo ex 10 2`   Run `main`: `cargo ex run 10 2`

use std::num::ParseIntError;

fn total(text: &str) -> Result<i32, ParseIntError> {
    todo!()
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
