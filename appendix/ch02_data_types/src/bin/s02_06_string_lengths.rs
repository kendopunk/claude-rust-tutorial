//! # Answer 2.6: How long is a string?
//!
//! ## Why
//!
//! ASCII is 1 byte per char. 'é' (U+00E9) is one char in 2 bytes. "e\u{301}" looks identical
//! but is two chars, 1 + 2 bytes. The crab is one char in 4 bytes. Neither count is "what a
//! human sees"; that's a grapheme cluster, which needs a crate such as unicode-segmentation.

/// (bytes, chars)
const RUST: (usize, usize) = (4, 4);
const E_ACUTE: (usize, usize) = (2, 1);
const E_COMBINING: (usize, usize) = (3, 2);
const CRAB: (usize, usize) = (4, 1);

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure(s: &str) -> (usize, usize) {
        (s.len(), s.chars().count())
    }
    #[test]
    fn predictions() {
        assert!(measure("Rust") == RUST, "Rust");
        assert!(measure("\u{e9}") == E_ACUTE, "precomposed e-acute");
        assert!(measure("e\u{301}") == E_COMBINING, "e + combining accent");
        assert!(measure("\u{1F980}") == CRAB, "crab");
    }
}
