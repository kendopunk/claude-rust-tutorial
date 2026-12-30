//! # Answer 14.7: already borrowed: BorrowMutError
//!
//! ## Why
//!
//! `items` is a `Ref` guard that lives to the end of the function, so `borrow_mut` finds an
//! active borrow. Limiting the read to one statement (or an inner block, or `drop(items)`)
//! fixes it. The compiler can't catch this, which is the price of `RefCell`.

use std::cell::RefCell;

/// Appends `value` unless it's present. Returns the new length.
fn dedupe_push(list: &RefCell<Vec<i32>>, value: i32) -> usize {
    let mut items = list.borrow_mut();
    if !items.contains(&value) {
        items.push(value);
    }
    items.len()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushes_new() {
        let list = RefCell::new(vec![1]);
        assert_eq!(dedupe_push(&list, 2), 2);
        assert_eq!(dedupe_push(&list, 2), 2);
        assert_eq!(*list.borrow(), [1, 2]);
    }
}
