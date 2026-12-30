//! # Answer 18.6: Working with paths
//!
//! ## Why
//!
//! Paths needn't be valid UTF-8, hence `OsStr`. Avoid `format!` with `display()` for building
//! paths, as it's lossy. `with_extension("bak")` would *replace* `.txt`.

use std::path::{Path, PathBuf};

fn backup_path(path: &Path) -> Option<PathBuf> {
    let mut name = path.file_name()?.to_os_string();
    name.push(".bak");
    Some(path.parent()?.join("backup").join(name))
}

fn is_source(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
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
