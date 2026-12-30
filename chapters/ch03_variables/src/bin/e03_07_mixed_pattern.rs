//! # 3.7: Mutability inside patterns
//!
//! **Fix it: this file does not compile yet**
//!
//! `mut` applies to one binding, not to a whole pattern. Fix this without adding any extra
//! `let` statements.
//!
//! ## Hints
//!
//! 1. Where in `(name, stock)` could a keyword go so that it affects only one of the two?
//!
//! Check: `cargo ex 3 7`   Run `main`: `cargo ex run 3 7`

fn sell(item: (String, u32), quantity: u32) -> String {
    let (name, stock) = item;
    stock = stock.saturating_sub(quantity);
    format!("{name}: {stock} left")
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sells() {
        assert_eq!(sell(("pen".into(), 5), 2), "pen: 3 left");
        assert_eq!(sell(("cap".into(), 1), 9), "cap: 0 left");
    }
}
