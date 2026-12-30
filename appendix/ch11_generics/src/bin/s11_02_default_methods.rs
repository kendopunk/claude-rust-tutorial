//! # Answer 11.2: Traits with default methods
//!
//! ## Why
//!
//! A trait needs only a small required core; everything built on it can be a default.
//! `Iterator` is the extreme case: `next` is required, and dozens of methods come free.

trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        let name = self.name();
        let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        format!("{article} {name}")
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

    fn describe(&self) -> String {
        format!("unit #{}", self.id)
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
