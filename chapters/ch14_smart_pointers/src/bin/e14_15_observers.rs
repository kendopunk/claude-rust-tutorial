//! # 14.15: Observers that may disappear
//!
//! **Implement: replace each `todo!()`**
//!
//! A subject notifies its observers without keeping them alive. `notify` skips and removes
//! observers that no longer exist, and returns how many it reached.
//!
//! ## Hints
//!
//! 1. Which smart pointer observes without owning?
//! 2. `retain` can do the notifying and the cleaning up in one pass.
//!
//! Check: `cargo ex 14 15`   Run `main`: `cargo ex run 14 15`

use std::cell::RefCell;
use std::rc::{Rc, Weak};

trait Observer {
    fn update(&self, value: i32);
}

#[derive(Default)]
struct Subject {
    observers: RefCell<Vec<Weak<dyn Observer>>>,
}

impl Subject {
    fn subscribe(&self, observer: Weak<dyn Observer>) {
        todo!()
    }

    fn notify(&self, value: i32) -> usize {
        todo!()
    }
}

#[derive(Default)]
struct Recorder(RefCell<Vec<i32>>);

impl Observer for Recorder {
    fn update(&self, value: i32) {
        self.0.borrow_mut().push(value);
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notifies_the_living() {
        let subject = Subject::default();
        let (a, b) = (Rc::new(Recorder::default()), Rc::new(Recorder::default()));
        let (weak_a, weak_b) = (Rc::downgrade(&a), Rc::downgrade(&b));
        subject.subscribe(weak_a);
        subject.subscribe(weak_b);
        assert_eq!(subject.notify(1), 2);
        drop(b);
        assert_eq!(subject.notify(2), 1);
        assert_eq!(subject.observers.borrow().len(), 1);
        assert_eq!(*a.0.borrow(), [1, 2]);
    }
}
