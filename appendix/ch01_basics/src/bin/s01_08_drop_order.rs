//! # Answer 1.8: When do locals go away?
//!
//! ## Why
//!
//! Locals drop in *reverse* declaration order, at the end of their own scope. `c` lives in the
//! inner block so it goes first. Shadowing `a` doesn't drop the first value; it just becomes
//! unnameable and still lives until the end of the function. Hence c, a2, b, a1.

use std::cell::RefCell;

struct Noisy<'a>(&'static str, &'a RefCell<Vec<&'static str>>);

impl Drop for Noisy<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

fn scenario(log: &RefCell<Vec<&'static str>>) {
    let a = Noisy("a1", log);
    let b = Noisy("b", log);
    {
        let c = Noisy("c", log);
    }
    let a = Noisy("a2", log);
}

const ANSWER: &str = "c,a2,b,a1";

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
            "not quite: remember the order is not declaration order"
        );
    }
}
