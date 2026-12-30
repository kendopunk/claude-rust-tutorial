//! # 7.11: Implementing Ord
//!
//! **Implement: replace each `todo!()`**
//!
//! Order tasks by priority with the *highest first*, then by name alphabetically. Keep `Ord`,
//! `PartialOrd`, `Eq` and `PartialEq` consistent with each other.
//!
//! ## Hints
//!
//! 1. `Ordering` has a combinator for tie-breaking: `then_with`.
//! 2. Swapping the operands of `cmp` reverses an ordering.
//! 3. `partial_cmp` shouldn't contain any logic of its own.
//!
//! Check: `cargo ex 7 11`   Run `main`: `cargo ex run 7 11`

use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
struct Task {
    name: String,
    priority: u8,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        todo!()
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(name: &str, priority: u8) -> Task {
        Task {
            name: name.into(),
            priority,
        }
    }
    #[test]
    fn sorts() {
        let mut v = vec![task("b", 1), task("z", 9), task("a", 1), task("m", 5)];
        v.sort();
        let names: Vec<_> = v.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["z", "m", "a", "b"]);
    }
    #[test]
    fn comparison_operators() {
        assert!(task("x", 9) < task("a", 1));
    }
}
