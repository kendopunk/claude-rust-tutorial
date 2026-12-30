//! # Answer 6.3: Slicing in the middle of a character
//!
//! ## Why
//!
//! `char_indices().nth(max)` gives the offset of the first character to leave out, always a
//! valid boundary. If there's no such character, the string is already short enough.

fn truncate(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((end, _)) => &s[..end],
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
    fn ascii() {
        assert_eq!(truncate("hello", 3), "hel");
        assert_eq!(truncate("hi", 3), "hi");
    }
    #[test]
    fn unicode() {
        assert_eq!(truncate("žluťoučký", 4), "žluť");
        assert_eq!(truncate("日本語", 1), "日");
        assert_eq!(truncate("日本語", 0), "");
    }
}
