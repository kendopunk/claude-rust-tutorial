//! # 18.10: Filtering a large file
//!
//! **Implement: replace each `todo!()`**
//!
//! Copy all the lines containing `needle` from one file to another, with buffering on both
//! sides, reusing one line buffer. Lines must be copied exactly, including a missing newline at
//! the very end.
//!
//! ## Hints
//!
//! 1. `read_line` appends to its buffer and returns 0 at the end of the file. It keeps the
//!    `\n`.
//! 2. What must you do with the buffer before each round?
//!
//! Check: `cargo ex 18 10`   Run `main`: `cargo ex run 18 10`

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

/// Returns the number of lines copied.
fn grep_to(from: &Path, to: &Path, needle: &str) -> io::Result<usize> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a"), dir.path().join("b"));
        std::fs::write(&a, "ERR 1\r\nok\nERR 2").unwrap();
        assert_eq!(grep_to(&a, &b, "ERR").unwrap(), 2);
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "ERR 1\r\nERR 2");
    }
}
