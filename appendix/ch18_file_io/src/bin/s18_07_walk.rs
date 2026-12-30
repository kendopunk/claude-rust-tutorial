//! # Answer 18.7: Walking a directory tree
//!
//! ## Why
//!
//! `read_dir` yields entries in no particular order, hence the sort. An explicit stack avoids
//! deep recursion. Following symlinks can lead to infinite loops. `walkdir` and `ignore` are
//! the crates to reach for.

use std::path::{Path, PathBuf};
use std::{fs, io};

fn files(root: &Path) -> io::Result<Vec<(PathBuf, u64)>> {
    let mut found = vec![];
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() {
                let path = entry.path();
                let relative = path.strip_prefix(root).expect("below root").to_path_buf();
                found.push((relative, entry.metadata()?.len()));
            }
        }
    }
    found.sort();
    Ok(found)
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
