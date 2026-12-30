//! # Answer 1.7: An `if` without an `else`
//!
//! ## Why
//!
//! An `if` without `else` has type `()`, because there must be some value when the condition is
//! false. When the result is used, every path needs an `else` of the same type.

fn discount(member: bool, points: u32) -> u32 {
    if member {
        if points > 100 { 20 } else { 5 }
    } else {
        0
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
