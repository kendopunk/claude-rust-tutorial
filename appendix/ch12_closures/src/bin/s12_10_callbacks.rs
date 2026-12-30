//! # Answer 12.10: An event emitter
//!
//! ## Why
//!
//! `Box<dyn FnMut(&str) + 'a>` replaces the default `'static` bound with `'a`, so handlers can
//! hold references to locals. The emitter then can't outlive those locals.

use std::collections::HashMap;

#[derive(Default)]
struct Emitter<'a> {
    handlers: HashMap<String, Vec<Box<dyn FnMut(&str) + 'a>>>,
}

impl<'a> Emitter<'a> {
    fn on(&mut self, event: &str, handler: impl FnMut(&str) + 'a) {
        self.handlers
            .entry(event.to_string())
            .or_default()
            .push(Box::new(handler));
    }

    fn emit(&mut self, event: &str, payload: &str) -> usize {
        let Some(handlers) = self.handlers.get_mut(event) else {
            return 0;
        };
        for handler in handlers.iter_mut() {
            handler(payload);
        }
        handlers.len()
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
