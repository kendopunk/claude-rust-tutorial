//! # 6.3: Slicing in the middle of a character
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `truncate` works in English and panics in most other languages. Make it return at most `max`
//! *characters*, still without allocating.
//!
//! ## Hints
//!
//! 1. String indices are byte offsets and must fall on a character boundary.
//! 2. `char_indices` pairs each character with its byte offset. Which one marks the cut?
//!
//! Check: `cargo ex 6 3`   Run `main`: `cargo ex run 6 3`

fn truncate(s: &str, max: usize) -> &str {
    if s.len() <= max { s } else { &s[..max] }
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
