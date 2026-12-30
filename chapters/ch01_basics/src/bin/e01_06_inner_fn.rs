//! # 1.6: Nested functions and their surroundings
//!
//! **Fix it: this file does not compile yet**
//!
//! `total_with_tax` defines a helper inside itself, but the helper can't see what it needs. Fix
//! it while keeping `add_tax` a nested `fn` item (not a closure).
//!
//! ## Hints
//!
//! 1. A nested `fn` is scoped inside the outer function, but that only affects its *name*.
//! 2. How does any ordinary function receive data?
//!
//! Check: `cargo ex 1 6`   Run `main`: `cargo ex run 1 6`

fn total_with_tax(prices: &[u32], tax_percent: u32) -> u32 {
    fn add_tax(price: u32) -> u32 {
        price + price * tax_percent / 100
    }

    let mut total = 0;
    for &p in prices {
        total += add_tax(p);
    }
    total
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taxed() {
        assert_eq!(total_with_tax(&[100, 200], 10), 330);
        assert_eq!(total_with_tax(&[], 10), 0);
    }
}
