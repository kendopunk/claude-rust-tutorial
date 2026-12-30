//! # Answer 3.12: Changing elements in place
//!
//! ## Why
//!
//! `for p in prices` over a `&mut Vec<u32>` calls `into_iter` on the mutable reference and
//! moves it, making `prices` unusable later. `prices.iter_mut()` reborrows instead (as does
//! `&mut *prices`), and yields `&mut u32`, so `*p` is assignable.

fn raise(prices: &mut Vec<u32>, percent: u32) -> Option<u32> {
    for p in prices.iter_mut() {
        *p += *p * percent / 100;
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
