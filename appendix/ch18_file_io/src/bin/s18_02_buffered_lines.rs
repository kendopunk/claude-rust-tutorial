//! # Answer 18.2: Line by line
//!
//! ## Why
//!
//! `BufReader` cuts down on system calls, and `lines()` holds only a single line at a time. It
//! allocates a `String` per line; `read_line` with a reused buffer avoids that when performance
//! matters.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn longest_line(path: &Path) -> io::Result<Option<(usize, String)>> {
    let mut best: Option<(usize, String)> = None;
    for (i, line) in BufReader::new(File::open(path)?).lines().enumerate() {
        let line = line?;
        if best.as_ref().is_none_or(|(_, b)| line.len() > b.len()) {
            best = Some((i + 1, line));
        }
    }
    Ok(best)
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
