//! # Answer 4.5: Ownership in, ownership out
//!
//! ## Why
//!
//! Taking `String` by value transfers the buffer, so `push_str` can grow it in place.
//! `format!("{list}, {item}")` gives the same text but always allocates.

fn append(mut list: String, item: &str) -> String {
    if !list.is_empty() {
        list.push_str(", ");
    }
    list.push_str(item);
    list
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends() {
        assert_eq!(append(String::new(), "a"), "a");
        assert_eq!(append("a".into(), "b"), "a, b");
    }
    #[test]
    fn reuses_the_buffer() {
        let mut s = String::with_capacity(64);
        s.push('a');
        let before = s.as_ptr();
        let joined = append(s, "b");
        assert_eq!(joined.as_ptr(), before);
    }
}
