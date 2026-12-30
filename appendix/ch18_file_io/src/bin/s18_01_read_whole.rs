//! # Answer 18.1: Reading a whole file
//!
//! ## Why
//!
//! For small text files, reading everything at once is simplest. It fails with `InvalidData` if
//! the content isn't UTF-8; use `fs::read` for arbitrary bytes. `impl AsRef<Path>` accepts
//! strings and paths alike.

use std::{fs, io, path::Path};

fn wc(path: impl AsRef<Path>) -> io::Result<(usize, usize, usize)> {
    let text = fs::read_to_string(path)?;
    Ok((
        text.lines().count(),
        text.split_whitespace().count(),
        text.len(),
    ))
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
