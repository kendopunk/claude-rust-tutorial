//! # 4.1: Used after it was given away
//!
//! **Fix it: this file does not compile yet**
//!
//! Fix the use of a moved value. There should be no `clone` anywhere.
//!
//! ## Hints
//!
//! 1. Does `shout` need to own the string to do its job?
//!
//! Check: `cargo ex 4 1`   Run `main`: `cargo ex run 4 1`

fn shout(text: String) -> String {
    text.to_uppercase()
}

fn both(text: String) -> (String, String) {
    let loud = shout(text);
    (text, loud)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_both() {
        assert_eq!(both("hi".into()), ("hi".into(), "HI".into()));
    }
}
