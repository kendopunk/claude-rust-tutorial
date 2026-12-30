//! # Answer 14.6: Trees with parent links
//!
//! ## Why
//!
//! Strong links down and weak links up avoid a reference cycle, so dropping the root frees the
//! whole tree. `upgrade` gives `None` for a root (`Weak::new()`) or if the parent has gone.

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
        *child.parent.borrow_mut() = Rc::downgrade(self);
        self.children.borrow_mut().push(Rc::clone(child));
    }

    fn path(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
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
