//! # 14.6: Trees with parent links
//!
//! **Implement: replace each `todo!()`**
//!
//! Children are owned by their parents, and refer back with `Weak`. Implement `add_child` and
//! `path`, which gives the names from the root down, joined with `/`.
//!
//! ## Hints
//!
//! 1. Which direction owns, and which only observes?
//! 2. `upgrade` returns an `Option<Rc<_>>`. What does `None` mean here?
//!
//! Check: `cargo ex 14 6`   Run `main`: `cargo ex run 14 6`

use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    fn new(name: &str) -> Rc<Node> {
        Rc::new(Node {
            name: name.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![]),
        })
    }

    fn add_child(self: &Rc<Self>, child: &Rc<Node>) {
        todo!()
    }

    fn path(&self) -> String {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_paths() {
        let (root, usr, bin) = (Node::new("root"), Node::new("usr"), Node::new("bin"));
        root.add_child(&usr);
        usr.add_child(&bin);
        assert_eq!(bin.path(), "root/usr/bin");
        assert_eq!(root.children.borrow().len(), 1);
    }
    #[test]
    fn no_leaks() {
        let root = Node::new("root");
        let child = Node::new("child");
        root.add_child(&child);
        assert_eq!((Rc::strong_count(&root), Rc::strong_count(&child)), (1, 2));
        drop(root);
        assert_eq!(child.path(), "child");
    }
}
