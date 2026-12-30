//! # Answer 1.9: `_` is not `_name`
//!
//! ## Why
//!
//! `let _ = expr` binds nothing, so the temporary is dropped at the end of that statement. `let
//! _guard = expr` is a real binding that lives to the end of the scope. So: temp, end, guard.
//! `let _ = mutex.lock()` therefore unlocks immediately, which is almost never what you want.

use std::cell::RefCell;

struct Noisy<'a>(&'static str, &'a RefCell<Vec<&'static str>>);

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

fn scenario(log: &RefCell<Vec<&'static str>>) {
    let _guard = Noisy("guard", log);
    let _ = Noisy("temp", log);
    log.borrow_mut().push("end");
}

const ANSWER: &str = "temp,end,guard";

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prediction() {
        let log = RefCell::new(vec![]);
        scenario(&log);
        assert!(
            log.borrow().join(",") == ANSWER,
            "not quite: what does each pattern bind?"
        );
    }
}
