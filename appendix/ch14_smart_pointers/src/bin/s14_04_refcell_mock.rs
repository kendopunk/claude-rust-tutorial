//! # Answer 14.4: RefCell for a test double
//!
//! ## Why
//!
//! `RefCell` moves the borrow check to run time: `borrow_mut` panics if any other borrow is
//! active. Keeping the guard within a single statement, as here, avoids trouble.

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
        self.sent.borrow_mut().push(message.to_string());
    }
}

/// Assume `max > 0`.
fn check(notifier: &dyn Notifier, used: u32, max: u32) {
    match u64::from(used) * 100 / u64::from(max) {
        90.. => notifier.send("over 90%"),
        75.. => notifier.send("over 75%"),
        _ => {}
    }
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
