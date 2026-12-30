//! # 1.1: Blocks are expressions
//!
//! **Fix it: this file does not compile yet**
//!
//! `shipping_cost` should return a price computed inside a block, but the types don't line up.
//! Make it compile without adding a `return` keyword.
//!
//! ## Hints
//!
//! 1. Read the compiler's "expected ..., found ..." carefully: which type did the block
//!    produce?
//! 2. What is the difference between a statement and an expression in the last line of a block?
//!
//! Check: `cargo ex 1 1`   Run `main`: `cargo ex run 1 1`

fn shipping_cost(weight_kg: u32, express: bool) -> u32 {
    let base: u32 = {
        let per_kg: u32 = if express { 7 } else { 3 };
        per_kg * weight_kg
    };
    base + 5
}

fn main() {
    // Scratch space: call your code from here and print things.
    let first = shipping_cost(100, false);
    let second = shipping_cost(200, true);
    dbg!(first);
    dbg!(second);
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
