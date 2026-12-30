//! # Answer 14.8: Checking at run time
//!
//! ## Why
//!
//! With one reader, another reader is fine (true) but a writer isn't (false). With one writer,
//! neither is allowed (false, false). Once all guards are gone, a writer succeeds (true). `let
//! _ = ` drops its guard at once and so never counts.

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

const ANSWER: Option<[bool; 5]> = Some([true, false, false, false, true]);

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
