//! # 18.7: Walking a directory tree
//!
//! **Implement: replace each `todo!()`**
//!
//! Return all the files below `root` with their sizes, as paths relative to `root`, sorted.
//! Don't follow symbolic links.
//!
//! ## Hints
//!
//! 1. Recursion or an explicit stack of directories: both work.
//! 2. `DirEntry::file_type` doesn't follow links, whereas `Path::is_dir` does.
//!
//! Check: `cargo ex 18 7`   Run `main`: `cargo ex run 18 7`

use std::path::{Path, PathBuf};
use std::{fs, io};

fn files(root: &Path) -> io::Result<Vec<(PathBuf, u64)>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("b/c")).unwrap();
        fs::write(root.join("z"), "12345").unwrap();
        fs::write(root.join("b/c/x"), "1").unwrap();
        fs::write(root.join("b/y"), "").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(root, root.join("b/loop")).unwrap();
        assert_eq!(
            files(root).unwrap(),
            [("b/c/x".into(), 1), ("b/y".into(), 0), ("z".into(), 5)]
        );
    }
}
