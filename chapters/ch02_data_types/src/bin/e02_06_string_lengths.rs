//! # 2.6: How long is a string?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Fill in the byte length and the number of `char`s for each string.
//!
//! ## Hints
//!
//! 1. `str::len` counts UTF-8 bytes. A `char` takes between 1 and 4 of them.
//! 2. `"e\u{301}"` is the letter e followed by a combining accent.
//!
//! Check: `cargo ex 2 6`   Run `main`: `cargo ex run 2 6`

/// (bytes, chars)
const RUST: (usize, usize) = (0, 0);
const E_ACUTE: (usize, usize) = (0, 0);
const E_COMBINING: (usize, usize) = (0, 0);
const CRAB: (usize, usize) = (0, 0);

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
