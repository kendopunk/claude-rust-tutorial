//! # Answer 7.14: A guard that cleans up
//!
//! ## Why
//!
//! RAII: tie the cleanup to a value's lifetime rather than to a line of code. `Cell` allows
//! nested guards, since each holds only a shared borrow. Unwinding also runs `drop`.

use std::cell::Cell;

#[derive(Default)]
struct Indent {
    depth: Cell<usize>,
}

struct Guard<'a> {
    indent: &'a Indent,
}

impl Indent {
    fn enter(&self) -> Guard<'_> {
        self.depth.set(self.depth.get() + 1);
        Guard { indent: self }
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.indent.depth.set(self.indent.depth.get() - 1);
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nests() {
        let indent = Indent::default();
        {
            let _a = indent.enter();
            assert_eq!(indent.depth.get(), 1);
            {
                let _b = indent.enter();
                assert_eq!(indent.depth.get(), 2);
            }
            assert_eq!(indent.depth.get(), 1);
        }
        assert_eq!(indent.depth.get(), 0);
    }
    #[test]
    fn survives_panics() {
        let indent = Indent::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _g = indent.enter();
            std::panic::resume_unwind(Box::new("boom"));
        }));
        assert!(result.is_err());
        assert_eq!(indent.depth.get(), 0);
    }
}
