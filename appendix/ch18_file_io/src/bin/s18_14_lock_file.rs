//! # Answer 18.14: Creating exclusively
//!
//! ## Why
//!
//! `create_new` is atomic: exactly one process succeeds. Weakness: if a program crashes, the
//! file stays behind. For robust locking, the operating system's file locks (`File::lock`,
//! stable since 1.89) are released automatically.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct LockFile {
    path: PathBuf,
}

impl LockFile {
    fn acquire(path: &Path) -> io::Result<Option<LockFile>> {
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(mut file) => {
                let lock = LockFile {
                    path: path.to_path_buf(),
                };
                write!(file, "{}", std::process::id())?;
                Ok(Some(lock))
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(None),
            Err(e) => Err(e),
        }
    }
}

impl Drop for LockFile {
    fn drop(&mut self) {
        // Nothing useful can be done if this fails.
        let _ = fs::remove_file(&self.path);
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
