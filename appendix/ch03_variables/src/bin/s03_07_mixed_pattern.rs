//! # Answer 3.7: Mutability inside patterns
//!
//! ## Why
//!
//! In a pattern, `mut` is attached to each identifier: `let (name, mut stock) = ...`. The same
//! goes for function parameters and closure parameters, which are patterns too.

fn sell(item: (String, u32), quantity: u32) -> String {
    let (name, mut stock) = item;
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
