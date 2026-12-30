//! # 18.1: Reading a whole file
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the number of lines, words and bytes in a file, like `wc`.
//!
//! ## Hints
//!
//! 1. `fs::read_to_string` is the shortest route for small files.
//! 2. Every step can fail, so pass the error on.
//!
//! Check: `cargo ex 18 1`   Run `main`: `cargo ex run 18 1`

use std::{fs, io, path::Path};

fn wc(path: impl AsRef<Path>) -> io::Result<(usize, usize, usize)> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        fs::write(&path, "one two\nthrée\n").unwrap();
        assert_eq!(wc(&path).unwrap(), (2, 3, 15));
        assert!(wc(dir.path().join("missing")).is_err());
    }
}
