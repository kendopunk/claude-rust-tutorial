//! # 1.8: When do locals go away?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! `Noisy` records its name when dropped. Predict the order in which the names are logged and
//! fill in `ANSWER` (comma separated, no spaces, e.g. `"x,y,z"`).
//!
//! ## Hints
//!
//! 1. Values in one scope are dropped in a fixed order relative to their declaration.
//! 2. Shadowing hides a name. Does it destroy the value?
//!
//! Check: `cargo ex 1 8`   Run `main`: `cargo ex run 1 8`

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

const ANSWER: &str = "?";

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
