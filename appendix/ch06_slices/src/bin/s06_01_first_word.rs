//! # Answer 6.1: A slice of a string
//!
//! ## Why
//!
//! The returned `&str` points into `s`, so nothing is copied, and the borrow checker keeps `s`
//! alive and unchanged while the slice is in use. `s.split(' ').next()` is an equivalent
//! one-liner.

fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(end) => &s[..end],
        None => s,
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_word() {
        assert_eq!(first_word("hello big world"), "hello");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("größe zwei"), "größe");
    }
    #[test]
    fn does_not_allocate() {
        let s = String::from("a b");
        assert_eq!(first_word(&s).as_ptr(), s.as_ptr());
    }
}
