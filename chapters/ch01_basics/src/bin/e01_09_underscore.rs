//! # 1.9: `_` is not `_name`
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Same idea as the previous exercise, but with `_` and `_guard`. This distinction is behind
//! real bugs with lock guards. Predict the log; `"end"` is pushed as the function's last step.
//!
//! ## Hints
//!
//! 1. `_x` is a variable whose name silences a warning. `_` is a pattern.
//! 2. If nothing binds a temporary, how long does it live?
//!
//! Check: `cargo ex 1 9`   Run `main`: `cargo ex run 1 9`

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
            "not quite: what does each pattern bind?"
        );
    }
}
