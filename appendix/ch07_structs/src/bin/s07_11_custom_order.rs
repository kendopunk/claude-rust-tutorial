//! # Answer 7.11: Implementing Ord
//!
//! ## Why
//!
//! Write the logic once, in `cmp`, and have `partial_cmp` delegate with
//! `Some(self.cmp(other))`. All the fields take part in the comparison, so the derived
//! `PartialEq` agrees with `Ord`.

use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
struct Task {
    name: String,
    priority: u8,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .priority
            .cmp(&self.priority)
            .then_with(|| self.name.cmp(&other.name))
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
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
