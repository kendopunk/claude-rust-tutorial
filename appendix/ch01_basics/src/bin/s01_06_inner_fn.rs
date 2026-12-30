//! # Answer 1.6: Nested functions and their surroundings
//!
//! ## Why
//!
//! Nested `fn` items are ordinary functions whose names happen to be local. They can't capture
//! variables from the enclosing function; only closures can. So the rate has to be a parameter.

fn total_with_tax(prices: &[u32], tax_percent: u32) -> u32 {
    fn add_tax(price: u32, tax_percent: u32) -> u32 {
        price + price * tax_percent / 100
    }

    let mut total = 0;
    for &p in prices {
        total += add_tax(p, tax_percent);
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
