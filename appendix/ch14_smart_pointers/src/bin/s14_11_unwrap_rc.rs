//! # Answer 14.11: Getting the value back out
//!
//! ## Why
//!
//! `Rc::try_unwrap` returns the `Rc` again in `Err` if it's shared. `Rc::unwrap_or_clone`
//! packages the clone fallback. `Rc::into_inner` returns an `Option`. None of them are methods,
//! to avoid clashing with methods of `T`.

use std::cell::RefCell;
use std::rc::Rc;

fn into_inner(rc: Rc<String>) -> String {
    Rc::unwrap_or_clone(rc)
}

fn finish(log: Rc<RefCell<Vec<String>>>) -> Option<Vec<String>> {
    Rc::into_inner(log).map(RefCell::into_inner)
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
