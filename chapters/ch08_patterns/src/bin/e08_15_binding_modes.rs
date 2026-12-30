//! # 8.15: What type did I just bind?
//!
//! **Fix it: this file does not compile yet**
//!
//! Matching through a reference changes the type of the bindings. Fix the three type errors by
//! editing expressions, not the signature or patterns.
//!
//! ## Hints
//!
//! 1. When you match a `&Item` with a non-reference pattern, each binding becomes a reference.
//! 2. Which of these need dereferencing, and which need an owned copy?
//!
//! Check: `cargo ex 8 15`   Run `main`: `cargo ex run 8 15`

enum Item {
    Single(String),
    Weighted { name: String, grams: u32 },
}

fn summarize(item: &Item) -> (String, u32) {
    match item {
        Item::Single(name) => (name, 1),
        Item::Weighted { name, grams } => (name, grams),
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes() {
        assert_eq!(summarize(&Item::Single("egg".into())), ("egg".into(), 1));
        assert_eq!(
            summarize(&Item::Weighted {
                name: "rice".into(),
                grams: 500
            }),
            ("rice".into(), 500)
        );
    }
}
