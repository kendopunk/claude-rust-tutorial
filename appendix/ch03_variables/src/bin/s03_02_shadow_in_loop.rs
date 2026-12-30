//! # Answer 3.2: Shadowing or mutating?
//!
//! ## Why
//!
//! In `shadowing`, `let total = ...` makes a fresh binding every iteration and it dies at the
//! end of the body, so the outer `total` is still 0. In `mutating`, the outer variable is
//! updated: 1 + 2 + 3 = 6.

fn shadowing() -> i32 {
    let total = 0;
    for i in 1..=3 {
        let total = total + i;
    }
    total
}

fn mutating() -> i32 {
    let mut total = 0;
    for i in 1..=3 {
        total += i;
    }
    total
}

const SHADOWING: i32 = 0;
const MUTATING: i32 = 6;

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictions() {
        assert!(shadowing() == SHADOWING, "shadowing()");
        assert!(mutating() == MUTATING, "mutating()");
    }
}
