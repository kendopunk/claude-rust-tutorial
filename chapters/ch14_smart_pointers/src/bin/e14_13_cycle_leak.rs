//! # 14.13: A leak in safe Rust
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! An owner and its gadgets keep each other alive, so nothing is ever dropped. Break the cycle
//! by changing one field's type and the code that uses it.
//!
//! ## Hints
//!
//! 1. Draw the arrows. Which of the two links can be non-owning?
//! 2. A gadget needs its owner's name only if the owner still exists.
//!
//! Check: `cargo ex 14 13`   Run `main`: `cargo ex run 14 13`

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

thread_local!(static DROPPED: Cell<u32> = const { Cell::new(0) });

struct Owner {
    name: String,
    gadgets: RefCell<Vec<Rc<Gadget>>>,
}

struct Gadget {
    owner: Rc<Owner>,
}

impl Gadget {
    fn owner_name(&self) -> Option<String> {
        Some(self.owner.name.clone())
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
        owner: Rc::clone(&owner),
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
