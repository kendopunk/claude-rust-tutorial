//! # Answer 14.10: Copy-on-write with Rc
//!
//! ## Why
//!
//! `make_mut` returns `&mut T`, cloning first if the strong count is above 1. That gives cheap
//! value semantics. `Rc::get_mut` is the variant that returns `None` instead of cloning.

use std::rc::Rc;

struct Document {
    lines: Rc<Vec<String>>,
}

impl Document {
    fn snapshot(&self) -> Document {
        Document {
            lines: Rc::clone(&self.lines),
        }
    }

    fn edit(&mut self, line: usize, text: &str) {
        Rc::make_mut(&mut self.lines)[line] = text.to_string();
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
