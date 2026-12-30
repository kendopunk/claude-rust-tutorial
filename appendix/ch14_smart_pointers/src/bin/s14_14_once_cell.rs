//! # Answer 14.14: Caching behind &self
//!
//! ## Why
//!
//! A `OnceCell` can be written only once, so once set, its content never changes or moves and
//! plain `&T` is sound. `RefCell` would force you to return a `Ref` guard. `OnceLock` is the
//! thread-safe version.

use std::cell::{Cell, OnceCell};

#[derive(Default)]
struct Report {
    values: Vec<i32>,
    cached: OnceCell<String>,
    computed: Cell<u32>,
}

impl Report {
    fn compute(&self) -> String {
        self.computed.set(self.computed.get() + 1);
        format!(
            "{} values, sum {}",
            self.values.len(),
            self.values.iter().sum::<i32>()
        )
    }

    fn summary(&self) -> &str {
        self.cached.get_or_init(|| self.compute())
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_once() {
        let r = Report {
            values: vec![1, 2, 3],
            ..Default::default()
        };
        assert_eq!(r.computed.get(), 0);
        let (a, b) = (r.summary(), r.summary());
        assert_eq!((a, a.as_ptr()), ("3 values, sum 6", b.as_ptr()));
        assert_eq!(r.computed.get(), 1);
    }
}
