//! # 11.2: Traits with default methods
//!
//! **Implement: replace each `todo!()`**
//!
//! Implementors of `Describe` must supply only `name`. Provide `describe` as a default (`"a
//! NAME"`, or `"an NAME"` before a lowercase vowel), and override it for `Robot` to give `"unit
//! #ID"`.
//!
//! ## Hints
//!
//! 1. A default method can call the required ones through `self`.
//!
//! Check: `cargo ex 11 2`   Run `main`: `cargo ex run 11 2`

trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        todo!()
    }
}

struct Animal(&'static str);

struct Robot {
    id: u32,
}

impl Describe for Animal {
    fn name(&self) -> String {
        self.0.to_string()
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        "robot".to_string()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes() {
        assert_eq!(Animal("cat").describe(), "a cat");
        assert_eq!(Animal("owl").describe(), "an owl");
        assert_eq!(Robot { id: 7 }.describe(), "unit #7");
    }
}
