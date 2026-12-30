//! # Answer 14.13: A leak in safe Rust
//!
//! ## Why
//!
//! Two strong references in a cycle keep both counts above zero for ever. Making the back link
//! `Weak` breaks it. `Rc::new_cyclic` can be used to build such structures without a `RefCell`.
//! Leaking is safe in Rust, though rarely wanted.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

thread_local!(static DROPPED: Cell<u32> = const { Cell::new(0) });

struct Owner {
    name: String,
    gadgets: RefCell<Vec<Rc<Gadget>>>,
}

struct Gadget {
    owner: Weak<Owner>,
}

impl Gadget {
    fn owner_name(&self) -> Option<String> {
        self.owner.upgrade().map(|o| o.name.clone())
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        DROPPED.set(DROPPED.get() + 1);
    }
}

fn setup() -> (Rc<Owner>, Rc<Gadget>) {
    let owner = Rc::new(Owner {
        name: "Ann".into(),
        gadgets: RefCell::default(),
    });
    let gadget = Rc::new(Gadget {
        owner: Rc::downgrade(&owner),
    });
    owner.gadgets.borrow_mut().push(Rc::clone(&gadget));
    (owner, gadget)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_leak() {
        let (owner, gadget) = setup();
        assert_eq!(gadget.owner_name().as_deref(), Some("Ann"));
        drop(owner);
        assert_eq!(DROPPED.get(), 1, "the owner leaked");
        assert_eq!(gadget.owner_name(), None);
    }
}
