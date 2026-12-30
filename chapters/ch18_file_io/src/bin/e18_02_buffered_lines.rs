//! # 18.2: Line by line
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the longest line, and its 1-based number, without loading the entire file into
//! memory. On a tie, the first wins. `None` for an empty file.
//!
//! ## Hints
//!
//! 1. Wrap the file in a `BufReader`, and use `lines()` from the `BufRead` trait.
//! 2. Each line is itself an `io::Result<String>`.
//!
//! Check: `cargo ex 18 2`   Run `main`: `cargo ex run 18 2`

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn longest_line(path: &Path) -> io::Result<Option<(usize, String)>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_longest() {
        let file = tempfile::NamedTempFile::new().unwrap();
        assert_eq!(longest_line(file.path()).unwrap(), None);
        std::fs::write(file.path(), "a\nlong\nbb\nsame\n").unwrap();
        assert_eq!(longest_line(file.path()).unwrap(), Some((2, "long".into())));
    }
}
