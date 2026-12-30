//! # 18.3: Opening with options
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `log` should add a line to the end of the file, creating the file if necessary. Currently
//! the file only ever contains the last line.
//!
//! ## Hints
//!
//! 1. What does `File::create` do to a file that already exists?
//! 2. `OpenOptions` lets you combine modes.
//!
//! Check: `cargo ex 18 3`   Run `main`: `cargo ex run 18 3`

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

fn log(path: &Path, message: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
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
