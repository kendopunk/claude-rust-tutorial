//! # 18.6: Working with paths
//!
//! **Implement: replace each `todo!()`**
//!
//! `backup_path` puts a file into a `backup` directory next to it, and adds `.bak` to the full
//! name: `/a/b.txt` becomes `/a/backup/b.txt.bak`. Return `None` if the path has no file name.
//! `is_source` checks for the extension `rs`, ignoring case.
//!
//! ## Hints
//!
//! 1. `with_file_name`, `parent`, `file_name` and `join` take care of the separators.
//! 2. File names are `OsStr`, not `str`. `OsString::push` appends without conversion.
//!
//! Check: `cargo ex 18 6`   Run `main`: `cargo ex run 18 6`

use std::path::{Path, PathBuf};

fn backup_path(path: &Path) -> Option<PathBuf> {
    todo!()
}

fn is_source(path: &Path) -> bool {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_backup_path() {
        assert_eq!(
            backup_path(Path::new("/a/b.txt")),
            Some("/a/backup/b.txt.bak".into())
        );
        assert_eq!(backup_path(Path::new("b")), Some("backup/b.bak".into()));
        assert_eq!(backup_path(Path::new("/")), None);
        assert_eq!(backup_path(Path::new("a/..")), None);
    }
    #[test]
    fn checks_extension() {
        assert!(is_source(Path::new("src/main.rs")));
        assert!(is_source(Path::new("OLD.RS")));
        assert!(!is_source(Path::new("rs")));
        assert!(!is_source(Path::new("a.rs.txt")));
    }
}
