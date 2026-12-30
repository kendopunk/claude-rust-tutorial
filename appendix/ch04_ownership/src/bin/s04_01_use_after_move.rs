//! # Answer 4.1: Used after it was given away
//!
//! ## Why
//!
//! Taking `String` by value moves it into the function, which then drops it. `shout` only
//! reads, so it should borrow. `&str` is the most flexible choice, and `&String` coerces to it.

fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn both(text: String) -> (String, String) {
    let loud = shout(&text);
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
