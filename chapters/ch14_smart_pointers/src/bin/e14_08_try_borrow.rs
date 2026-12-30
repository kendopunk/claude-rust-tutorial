//! # 14.8: Checking at run time
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict whether each `try_borrow` / `try_borrow_mut` succeeds.
//!
//! ## Hints
//!
//! 1. The rule is the usual one: many readers or one writer.
//! 2. `Ref` and `RefMut` guards count for as long as they live.
//!
//! Check: `cargo ex 14 8`   Run `main`: `cargo ex run 14 8`

use std::cell::RefCell;

fn attempts() -> [bool; 5] {
    let cell = RefCell::new(0);
    let reader = cell.borrow();
    let a = cell.try_borrow().is_ok();
    let b = cell.try_borrow_mut().is_ok();
    drop(reader);
    let writer = cell.borrow_mut();
    let c = cell.try_borrow().is_ok();
    let d = cell.try_borrow_mut().is_ok();
    drop(writer);
    let _ = cell.borrow();
    let e = cell.try_borrow_mut().is_ok();
    [a, b, c, d, e]
}

const ANSWER: Option<[bool; 5]> = None; // e.g. Some([true, true, true, true, true])

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prediction() {
        assert!(Some(attempts()) == ANSWER, "not quite");
    }
}
