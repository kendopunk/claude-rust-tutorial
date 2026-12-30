//! # 10.1: `?` needs somewhere to go
//!
//! **Fix it: this file does not compile yet**
//!
//! `?` returns early with the error, so the function's return type has to allow it. Fix the
//! signature and whatever else that affects.
//!
//! ## Hints
//!
//! 1. What does `?` do with an `Err`?
//! 2. A function that returns `Result` also needs a value for the success case.
//!
//! Check: `cargo ex 10 1`   Run `main`: `cargo ex run 10 1`

use std::num::ParseIntError;

fn add(a: &str, b: &str) -> i32 {
    let sum = a.parse::<i32>()? + b.parse::<i32>()?;
    sum
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add("2", "40"), Ok(42));
        assert!(add("2", "x").is_err());
        assert!(add("", "1").is_err());
    }
}
