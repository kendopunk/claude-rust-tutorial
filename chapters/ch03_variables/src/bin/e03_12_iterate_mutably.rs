//! # 3.12: Changing elements in place
//!
//! **Fix it: this file does not compile yet**
//!
//! Raise every price by `percent` in place, then remove the most expensive item and return it.
//! Don't build a new vector, and keep the `for` loop.
//!
//! ## Hints
//!
//! 1. What item type does looping over `&v`, `&mut v` and `v` give you?
//! 2. To write to the element behind a reference, you have to dereference it.
//!
//! Check: `cargo ex 3 12`   Run `main`: `cargo ex run 3 12`

fn raise(prices: &mut Vec<u32>, percent: u32) -> Option<u32> {
    for p in prices.iter() {
        p += p * percent / 100;
    }
    prices.sort();
    prices.pop()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raises() {
        let mut v = vec![200, 100, 300];
        assert_eq!(raise(&mut v, 10), Some(330));
        assert_eq!(v, [110, 220]);
        assert_eq!(raise(&mut vec![], 10), None);
    }
}
