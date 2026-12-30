//! # 14.4: RefCell for a test double
//!
//! **Implement: replace each `todo!()`**
//!
//! `Notifier::send` takes `&self`, but the mock must remember what was sent. Implement the
//! mock, and `check`, which sends `"over 90%"` at 90% usage or more, `"over 75%"` at 75% or
//! more, and otherwise nothing.
//!
//! ## Hints
//!
//! 1. Which `RefCell` methods correspond to `&` and `&mut`?
//! 2. Watch out for overflow, and integer division, when computing the percentage.
//!
//! Check: `cargo ex 14 4`   Run `main`: `cargo ex run 14 4`

use std::cell::RefCell;

trait Notifier {
    fn send(&self, message: &str);
}

#[derive(Default)]
struct MockNotifier {
    sent: RefCell<Vec<String>>,
}

impl Notifier for MockNotifier {
    fn send(&self, message: &str) {
        todo!()
    }
}

/// Assume `max > 0`.
fn check(notifier: &dyn Notifier, used: u32, max: u32) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notifies() {
        let mock = MockNotifier::default();
        for used in [10, 75, 89, 90, 200] {
            check(&mock, used, 100);
        }
        check(&mock, u32::MAX, u32::MAX);
        assert_eq!(
            *mock.sent.borrow(),
            ["over 75%", "over 75%", "over 90%", "over 90%", "over 90%"]
        );
    }
}
