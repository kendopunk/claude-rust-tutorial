//! # Answer 18.10: Filtering a large file
//!
//! ## Why
//!
//! One reused `String` means no allocation per line. As `read_line` retains the line ending,
//! `write_all` reproduces the lines exactly. The explicit `flush` matters because `BufWriter`'s
//! `drop` ignores errors.

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;

/// Returns the number of lines copied.
fn grep_to(from: &Path, to: &Path, needle: &str) -> io::Result<usize> {
    let mut input = BufReader::new(File::open(from)?);
    let mut output = BufWriter::new(File::create(to)?);
    let mut line = String::new();
    let mut copied = 0;
    while input.read_line(&mut line)? > 0 {
        if line.contains(needle) {
            output.write_all(line.as_bytes())?;
            copied += 1;
        }
        line.clear();
    }
    output.flush()?;
    Ok(copied)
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
