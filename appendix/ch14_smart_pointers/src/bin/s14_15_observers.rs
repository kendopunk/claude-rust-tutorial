//! # Answer 14.15: Observers that may disappear
//!
//! ## Why
//!
//! With `Weak`, subscribing doesn't extend an observer's life, so there's no need to
//! unsubscribe explicitly. `retain` drops the entries whose `upgrade` fails. An observer that
//! subscribed during `notify` would cause a double borrow; collecting the live ones first
//! avoids that.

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
        self.observers.borrow_mut().push(observer);
    }

    fn notify(&self, value: i32) -> usize {
        let mut observers = self.observers.borrow_mut();
        observers.retain(|weak| match weak.upgrade() {
            Some(observer) => {
                observer.update(value);
                true
            }
            None => false,
        });
        observers.len()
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
