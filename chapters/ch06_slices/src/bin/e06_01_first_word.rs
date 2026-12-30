//! # 6.1: A slice of a string
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the first word of `s` as a slice, without allocating. Words are separated by single
//! spaces. With no space, the whole string is the word.
//!
//! ## Hints
//!
//! 1. `str::find` returns a byte offset, and that's what range indexing expects.
//!
//! Check: `cargo ex 6 1`   Run `main`: `cargo ex run 6 1`

fn first_word(s: &str) -> &str {
    todo!()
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
