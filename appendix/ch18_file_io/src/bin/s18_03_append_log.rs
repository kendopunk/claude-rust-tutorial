//! # Answer 18.3: Opening with options
//!
//! ## Why
//!
//! `File::create` truncates. `append(true)` implies write access and moves to the end before
//! each write, which makes it suitable for logs. `create(true)` creates the file only if it's
//! missing.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

fn log(path: &Path, message: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{message}")
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        log(&path, "one").unwrap();
        log(&path, "two").unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), "one\ntwo\n");
    }
}
