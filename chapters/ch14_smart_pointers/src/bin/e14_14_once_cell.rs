//! # 14.14: Caching behind &self
//!
//! **Implement: replace each `todo!()`**
//!
//! `Report::summary` is expensive, so compute it on the first call and return a `&str` to the
//! cached text afterwards, all through `&self`.
//!
//! ## Hints
//!
//! 1. Could you return a `&str` out of a `RefCell` without a guard? `OnceCell` can hand out
//!    plain references. Why?
//!
//! Check: `cargo ex 14 14`   Run `main`: `cargo ex run 14 14`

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
