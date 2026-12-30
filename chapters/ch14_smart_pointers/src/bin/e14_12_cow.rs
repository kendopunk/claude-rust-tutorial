//! # 14.12: Allocating only when necessary
//!
//! **Implement: replace each `todo!()`**
//!
//! Escape `<`, `>` and `&` for HTML (`&lt;`, `&gt;`, `&amp;`). Return the input unchanged and
//! *borrowed* if there's nothing to escape.
//!
//! ## Hints
//!
//! 1. `Cow<str>` is either `Borrowed(&str)` or `Owned(String)`.
//! 2. Check first; build a new string only if you must.
//!
//! Check: `cargo ex 14 12`   Run `main`: `cargo ex run 14 12`

use std::borrow::Cow;

fn escape(text: &str) -> Cow<'_, str> {
    todo!()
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
