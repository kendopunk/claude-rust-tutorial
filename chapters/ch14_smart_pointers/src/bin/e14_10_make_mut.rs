//! # 14.10: Copy-on-write with Rc
//!
//! **Implement: replace each `todo!()`**
//!
//! Snapshots of a document share their data until one is edited. Implement `snapshot`, which is
//! O(1), and `edit`, which must not affect other snapshots or copy when nobody else shares the
//! data.
//!
//! ## Hints
//!
//! 1. `Rc::make_mut` clones only if there are other owners.
//!
//! Check: `cargo ex 14 10`   Run `main`: `cargo ex run 14 10`

use std::rc::Rc;

struct Document {
    lines: Rc<Vec<String>>,
}

impl Document {
    fn snapshot(&self) -> Document {
        todo!()
    }

    fn edit(&mut self, line: usize, text: &str) {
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
    fn snapshots_are_independent() {
        let mut doc = Document {
            lines: Rc::new(vec!["a".into(), "b".into()]),
        };
        let old = doc.snapshot();
        assert!(Rc::ptr_eq(&doc.lines, &old.lines));
        doc.edit(0, "z");
        assert_eq!((doc.lines[0].as_str(), old.lines[0].as_str()), ("z", "a"));
    }
    #[test]
    fn unshared_edit_does_not_copy() {
        let mut doc = Document {
            lines: Rc::new(vec!["a".into()]),
        };
        let before = Rc::as_ptr(&doc.lines);
        doc.edit(0, "z");
        assert_eq!(Rc::as_ptr(&doc.lines), before);
    }
}
