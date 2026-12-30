//! # 18.12: Replacing a file safely
//!
//! **Implement: replace each `todo!()`**
//!
//! Replace a file's content so that readers see either the old or the new version, never half
//! of one, even if the program crashes. If `write` fails, the original must be untouched and no
//! temporary file left behind.
//!
//! ## Hints
//!
//! 1. Write to a temporary file, then rename it. Why must it be in the *same directory*?
//! 2. `NamedTempFile::new_in` cleans up by itself, and `persist` renames.
//!
//! Check: `cargo ex 18 12`   Run `main`: `cargo ex run 18 12`

use std::fs::File;
use std::io;
use std::path::Path;
use tempfile::NamedTempFile;

fn replace(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fs;
    use std::io::Write;
    #[test]
    fn replaces() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config");
        replace(&path, |f| f.write_all(b"one")).unwrap();
        replace(&path, |f| f.write_all(b"two")).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "two");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    #[test]
    fn failure_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config");
        fs::write(&path, "old").unwrap();
        let result = replace(&path, |f| {
            f.write_all(b"ne")?;
            // While writing, readers must still see the old version.
            assert_eq!(fs::read_to_string(&path)?, "old");
            Err(io::Error::other("crash"))
        });
        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
