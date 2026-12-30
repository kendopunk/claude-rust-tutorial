//! # 18.14: Creating exclusively
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a lock file: `acquire` creates the file containing the process id, and returns
//! `Ok(None)` if it already exists. The lock is released (and the file deleted) on drop.
//!
//! ## Hints
//!
//! 1. "Check, then create" is a race. `OpenOptions` has a mode that does both in a single step.
//! 2. Which error kind signals that the file is already there?
//!
//! Check: `cargo ex 18 14`   Run `main`: `cargo ex run 18 14`

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct LockFile {
    path: PathBuf,
}

impl LockFile {
    fn acquire(path: &Path) -> io::Result<Option<LockFile>> {
        todo!()
    }
}

impl Drop for LockFile {
    fn drop(&mut self) {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_others() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.lock");
        let lock = LockFile::acquire(&path).unwrap().expect("lock is free");
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            std::process::id().to_string()
        );
        assert!(LockFile::acquire(&path).unwrap().is_none());
        drop(lock);
        assert!(!path.exists());
        assert!(LockFile::acquire(&path).unwrap().is_some());
    }
    #[test]
    fn other_errors_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        assert!(LockFile::acquire(&dir.path().join("no/such/dir.lock")).is_err());
    }
}
