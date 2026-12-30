//! # 12.10: An event emitter
//!
//! **Implement: replace each `todo!()`**
//!
//! Handlers may modify their captured state, and may borrow local variables. `emit` calls the
//! handlers registered for that event, in order, and returns how many it called.
//!
//! ## Hints
//!
//! 1. The `'a` on the struct lets handlers borrow from the caller's stack.
//! 2. To call an `FnMut` in a collection, you need `&mut` access to it.
//!
//! Check: `cargo ex 12 10`   Run `main`: `cargo ex run 12 10`

use std::collections::HashMap;

#[derive(Default)]
struct Emitter<'a> {
    handlers: HashMap<String, Vec<Box<dyn FnMut(&str) + 'a>>>,
}

impl<'a> Emitter<'a> {
    fn on(&mut self, event: &str, handler: impl FnMut(&str) + 'a) {
        todo!()
    }

    fn emit(&mut self, event: &str, payload: &str) -> usize {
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
    fn emits() {
        let mut log = vec![];
        let mut total = 0;
        {
            let mut e = Emitter::default();
            e.on("msg", |p| log.push(p.to_string()));
            e.on("msg", |p| total += p.len());
            assert_eq!(e.emit("msg", "abc"), 2);
            assert_eq!(e.emit("msg", "de"), 2);
            assert_eq!(e.emit("other", "x"), 0);
        }
        assert_eq!(log, ["abc", "de"]);
        assert_eq!(total, 5);
    }
}
