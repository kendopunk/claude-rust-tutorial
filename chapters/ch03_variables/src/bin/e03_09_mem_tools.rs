//! # 3.9: swap, replace and take
//!
//! **Implement: replace each `todo!()`**
//!
//! Use the three functions in `std::mem` to implement these without cloning:
//! - `flush`: return the buffered lines and leave the buffer empty
//! - `rename`: set a new name, returning the old one
//! - `flip`: exchange `front` and `back`
//!
//! ## Hints
//!
//! 1. You can't move a field out of `&mut self`, but you can exchange it for something else.
//! 2. One of the three functions needs `T: Default`.
//!
//! Check: `cargo ex 3 9`   Run `main`: `cargo ex run 3 9`

use std::mem;

struct Editor {
    name: String,
    buffer: Vec<String>,
    front: String,
    back: String,
}

impl Editor {
    fn flush(&mut self) -> Vec<String> {
        todo!()
    }

    fn rename(&mut self, name: String) -> String {
        todo!()
    }

    fn flip(&mut self) {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> Editor {
        Editor {
            name: "a".into(),
            buffer: vec!["one".into(), "two".into()],
            front: "f".into(),
            back: "b".into(),
        }
    }
    #[test]
    fn flushes() {
        let mut e = editor();
        assert_eq!(e.flush(), ["one", "two"]);
        assert!(e.flush().is_empty());
    }
    #[test]
    fn renames_and_flips() {
        let mut e = editor();
        assert_eq!(e.rename("z".into()), "a");
        assert_eq!(e.name, "z");
        e.flip();
        assert_eq!((e.front.as_str(), e.back.as_str()), ("b", "f"));
    }
}
