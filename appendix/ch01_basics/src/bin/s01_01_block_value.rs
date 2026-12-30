//! # Answer 1.1: Blocks are expressions
//!
//! ## Why
//!
//! A block evaluates to its final expression. A trailing `;` turns that expression into a
//! statement, so the block evaluates to `()` instead. There were two of these: one in the inner
//! block and one at the end of the function.

fn shipping_cost(weight_kg: u32, express: bool) -> u32 {
    let base = {
        let per_kg = if express { 7 } else { 3 };
        per_kg * weight_kg
    };
    base + 5
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard() {
        assert_eq!(shipping_cost(2, false), 11);
    }
    #[test]
    fn express() {
        assert_eq!(shipping_cost(2, true), 19);
    }
}
