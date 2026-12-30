//! # 14.7: already borrowed: BorrowMutError
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `dedupe_push` panics at run time. Find out which borrow is still alive, and fix it.
//!
//! ## Hints
//!
//! 1. A `Ref` guard lives until it's dropped. Which scope does `items` have?
//!
//! Check: `cargo ex 14 7`   Run `main`: `cargo ex run 14 7`

use std::cell::RefCell;

/// Appends `value` unless it's present. Returns the new length.
fn dedupe_push(list: &RefCell<Vec<i32>>, value: i32) -> usize {
    let items = list.borrow();
    if !items.contains(&value) {
        list.borrow_mut().push(value);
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
