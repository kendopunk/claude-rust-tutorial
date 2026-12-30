//! # 4.3: A loop that eats its vector
//!
//! **Fix it: this file does not compile yet**
//!
//! Make `summary` compile without cloning.
//!
//! ## Hints
//!
//! 1. `for x in v` calls `IntoIterator::into_iter(v)`. What does that do with `v`?
//!
//! Check: `cargo ex 4 3`   Run `main`: `cargo ex run 4 3`

fn summary(names: Vec<String>) -> String {
    let mut letters = 0;
    for name in names {
        letters += name.len();
    }
    format!("{} names, {letters} letters", names.len())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes() {
        assert_eq!(
            summary(vec!["Al".into(), "Bea".into()]),
            "2 names, 5 letters"
        );
    }
}
