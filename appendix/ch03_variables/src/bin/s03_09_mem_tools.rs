//! # Answer 3.9: swap, replace and take
//!
//! ## Why
//!
//! Moving out from behind `&mut` would leave a hole. `mem::take` fills it with `Default`,
//! `mem::replace` with a value you supply, and `mem::swap` exchanges two places. All are plain
//! moves, with no heap allocation.

use std::mem;

struct Editor {
    name: String,
    buffer: Vec<String>,
    front: String,
    back: String,
}

impl Editor {
    fn flush(&mut self) -> Vec<String> {
        mem::take(&mut self.buffer)
    }

    fn rename(&mut self, name: String) -> String {
        mem::replace(&mut self.name, name)
    }

    fn flip(&mut self) {
        mem::swap(&mut self.front, &mut self.back);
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
