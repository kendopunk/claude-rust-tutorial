//! # 18.5: Reacting to particular errors
//!
//! **Implement: replace each `todo!()`**
//!
//! Load a counter from a file. A missing file means 0. Content that isn't a number is an error
//! of kind `InvalidData`. All other errors are passed on unchanged.
//!
//! ## Hints
//!
//! 1. Match on the result with a guard on `e.kind()`.
//! 2. Is it a good idea to check `path.exists()` first?
//!
//! Check: `cargo ex 18 5`   Run `main`: `cargo ex run 18 5`

use std::path::Path;
use std::{fs, io};

fn load_counter(path: &Path) -> io::Result<u64> {
    todo!()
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
