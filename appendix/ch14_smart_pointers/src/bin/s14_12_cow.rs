//! # Answer 14.12: Allocating only when necessary
//!
//! ## Why
//!
//! `Cow` lets the caller treat both cases as `&str` through `Deref`, and pays for allocation
//! only when needed. `String::from_utf8_lossy` returns a `Cow` for the same reason.

use std::borrow::Cow;

fn escape(text: &str) -> Cow<'_, str> {
    if !text.contains(['<', '>', '&']) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes() {
        assert_eq!(escape("a < b && c > d"), "a &lt; b &amp;&amp; c &gt; d");
        assert!(matches!(escape("a<"), Cow::Owned(_)));
    }
    #[test]
    fn borrows_when_clean() {
        assert!(matches!(escape("héllo"), Cow::Borrowed("héllo")));
    }
}
