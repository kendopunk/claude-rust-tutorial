//! # 13.1: A first pipeline
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the total price in cents of all available items in the category, with 10% off
//! (rounded down) for items over 1000 cents.
//!
//! ## Hints
//!
//! 1. Work out the steps first: select, transform, combine.
//!
//! Check: `cargo ex 13 1`   Run `main`: `cargo ex run 13 1`

struct Item {
    category: &'static str,
    cents: u32,
    available: bool,
}

fn total(items: &[Item], category: &str) -> u32 {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals() {
        let item = |category, cents, available| Item {
            category,
            cents,
            available,
        };
        let items = [
            item("tea", 1000, true),
            item("tea", 2005, true),
            item("tea", 1, false),
            item("mug", 7, true),
        ];
        assert_eq!(total(&items, "tea"), 2804);
        assert_eq!(total(&items, "hat"), 0);
    }
}
