//! # Answer 18.12: Replacing a file safely
//!
//! ## Why
//!
//! A rename within a file system is atomic, but across file systems it isn't possible; hence
//! the same directory. `sync_all` before the rename ensures the data is on disk before the name
//! points at it. If anything fails, dropping the `NamedTempFile` deletes it.

use std::fs::File;
use std::io;
use std::path::Path;
use tempfile::NamedTempFile;

fn replace(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    // The parent of a bare file name is "", which means the current directory.
    let dir = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let mut temp = NamedTempFile::new_in(dir)?;
    write(temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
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
