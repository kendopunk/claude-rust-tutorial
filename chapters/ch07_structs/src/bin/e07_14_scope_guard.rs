//! # 7.14: A guard that cleans up
//!
//! **Implement: replace each `todo!()`**
//!
//! `Indent` tracks nesting depth. `enter` increases the depth and returns a guard that
//! decreases it again when it's dropped, even if the code in between panics or returns early.
//!
//! ## Hints
//!
//! 1. The guard needs access to the counter, so it can borrow it. How does it then change it?
//! 2. Which trait runs code at the end of a value's life?
//!
//! Check: `cargo ex 7 14`   Run `main`: `cargo ex run 7 14`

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
        todo!()
    }
}

// Clean up here.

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
