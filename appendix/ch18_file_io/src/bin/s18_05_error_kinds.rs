//! # Answer 18.5: Reacting to particular errors
//!
//! ## Why
//!
//! Checking `exists()` first is a race: the file may vanish or appear in between. Just try, and
//! interpret the error. `io::Error::new(kind, source)` wraps any other error.

use std::path::Path;
use std::{fs, io};

fn load_counter(path: &Path) -> io::Result<u64> {
    match fs::read_to_string(path) {
        Ok(text) => text
            .trim()
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e),
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("count");
        assert_eq!(load_counter(&path).unwrap(), 0);
        fs::write(&path, "42\n").unwrap();
        assert_eq!(load_counter(&path).unwrap(), 42);
        fs::write(&path, "many").unwrap();
        assert_eq!(
            load_counter(&path).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        // Reading a directory is an error, but not "not found".
        assert!(load_counter(dir.path()).is_err());
    }
}
