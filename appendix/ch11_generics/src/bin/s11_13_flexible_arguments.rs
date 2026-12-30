//! # Answer 11.13: AsRef, Into and IntoIterator
//!
//! ## Why
//!
//! `AsRef` is a cheap borrow, so it's right for reading. `Into<String>` avoids a copy if the
//! caller already owns a `String`. `IntoIterator<Item: AsRef<str>>` accepts vectors, arrays,
//! slices and iterator chains.

struct Tag(String);

fn is_shouting(text: impl AsRef<str>) -> bool {
    let text = text.as_ref();
    !text.is_empty() && !text.chars().any(char::is_lowercase)
}

fn tag(name: impl Into<String>) -> Tag {
    Tag(name.into())
}

fn total_len(items: impl IntoIterator<Item: AsRef<str>>) -> usize {
    items.into_iter().map(|i| i.as_ref().len()).sum()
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
