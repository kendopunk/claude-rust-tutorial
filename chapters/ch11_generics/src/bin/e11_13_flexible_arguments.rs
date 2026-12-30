//! # 11.13: AsRef, Into and IntoIterator
//!
//! **Fix it: this file does not compile yet**
//!
//! Implement three functions with generic parameters that accept many argument types. The tests
//! show what must be accepted.
//!
//! ## Hints
//!
//! 1. Use `AsRef<str>` to look, `Into<String>` to own, and `IntoIterator` to loop.
//! 2. For a sequence of string-like things, combine two of them.
//!
//! Check: `cargo ex 11 13`   Run `main`: `cargo ex run 11 13`

struct Tag(String);

// Make these generic.
fn is_shouting(text: &str) -> bool {
    todo!()
}

fn tag(name: &str) -> Tag {
    todo!()
}

fn total_len(items: &[&str]) -> usize {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_ref() {
        // True for non-empty text with no lowercase letters.
        assert!(is_shouting("HEY 1"));
        assert!(!is_shouting(String::from("Hey")));
        assert!(!is_shouting(&String::new()));
    }
    #[test]
    fn into() {
        let owned = String::from("a");
        let ptr = owned.as_ptr();
        assert_eq!(tag(owned).0.as_ptr(), ptr);
        assert_eq!(tag("b").0, "b");
        assert_eq!(tag('c').0, "c");
    }
    #[test]
    fn into_iterator() {
        assert_eq!(total_len(["ab", "c"]), 3);
        assert_eq!(total_len(vec![String::from("abc")]), 3);
        assert_eq!(total_len("a bb".split(' ')), 3);
    }
}
