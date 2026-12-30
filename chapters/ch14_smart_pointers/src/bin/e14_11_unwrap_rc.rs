//! # 14.11: Getting the value back out
//!
//! **Implement: replace each `todo!()`**
//!
//! `into_inner` returns the owned value if `rc` is the only owner, and otherwise a clone.
//! `finish` unwraps an `Rc<RefCell<Vec<_>>>` completely, or returns `None` if it's still
//! shared.
//!
//! ## Hints
//!
//! 1. You can't move out of an `Rc` by dereferencing. Which associated function tries?
//! 2. `RefCell` has a method that consumes it.
//!
//! Check: `cargo ex 14 11`   Run `main`: `cargo ex run 14 11`

use std::cell::RefCell;
use std::rc::Rc;

fn into_inner(rc: Rc<String>) -> String {
    todo!()
}

fn finish(log: Rc<RefCell<Vec<String>>>) -> Option<Vec<String>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_when_unique() {
        let rc = Rc::new(String::from("abc"));
        let ptr = rc.as_ptr();
        let s = into_inner(rc);
        assert_eq!((s.as_str(), s.as_ptr()), ("abc", ptr));
    }
    #[test]
    fn clones_when_shared() {
        let rc = Rc::new(String::from("abc"));
        assert_eq!(into_inner(Rc::clone(&rc)), *rc);
    }
    #[test]
    fn finishes() {
        let log = Rc::new(RefCell::new(vec!["x".to_string()]));
        assert_eq!(finish(Rc::clone(&log)), None);
        assert_eq!(finish(log), Some(vec!["x".to_string()]));
    }
}
