//! # Answer 10.1: `?` needs somewhere to go
//!
//! ## Why
//!
//! `?` expands to an early `return Err(e.into())`, so the function must return a compatible
//! `Result`. The happy path must then end with `Ok(..)`.

use std::num::ParseIntError;

fn add(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let sum = a.parse::<i32>()? + b.parse::<i32>()?;
    Ok(sum)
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
