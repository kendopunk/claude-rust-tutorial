//! # Answer 13.1: A first pipeline
//!
//! ## Why
//!
//! `filter` -> `map` -> `sum`. Nothing runs until `sum` asks for values, and no intermediate
//! collection is built.

struct Item {
    category: &'static str,
    cents: u32,
    available: bool,
}

fn total(items: &[Item], category: &str) -> u32 {
    items
        .iter()
        .filter(|i| i.available && i.category == category)
        .map(|i| {
            if i.cents > 1000 {
                i.cents * 9 / 10
            } else {
                i.cents
            }
        })
        .sum()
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
