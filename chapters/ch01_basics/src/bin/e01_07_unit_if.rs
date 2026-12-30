//! # 1.7: An `if` without an `else`
//!
//! **Fix it: this file does not compile yet**
//!
//! `discount` should give 20 to members with more than 100 points, 5 to other members, and 0 to
//! everyone else. The compiler rejects this version. Repair it, keeping it one expression with
//! no `return`.
//!
//! ## Hints
//!
//! 1. What does an `if` with no `else` evaluate to when the condition is false?
//! 2. Every branch of an expression must agree on one type.
//!
//! Check: `cargo ex 1 7`   Run `main`: `cargo ex run 1 7`

fn discount(member: bool, points: u32) -> u32 {
    if member {
        if points > 100 {
            20
        }
        5
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discounts() {
        assert_eq!(discount(true, 101), 20);
        assert_eq!(discount(true, 100), 5);
        assert_eq!(discount(false, 500), 0);
    }
}
