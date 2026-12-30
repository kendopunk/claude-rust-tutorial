//! # 12.9: Closures as sort keys
//!
//! **Implement: replace each `todo!()`**
//!
//! Sort files by extension, then by size descending, then by name. Files with no extension come
//! first. Do it in one call with a single closure.
//!
//! ## Hints
//!
//! 1. `Option`s are ordered too: `None < Some(_)`.
//! 2. `sort_by` with `cmp` and `then` avoids the lifetime problem of `sort_by_key` with
//!    borrowed keys.
//!
//! Check: `cargo ex 12 9`   Run `main`: `cargo ex run 12 9`

#[derive(Debug, Clone, PartialEq)]
struct File {
    name: String,
    size: u64,
}

fn extension(name: &str) -> Option<&str> {
    name.rsplit_once('.').map(|(_, ext)| ext)
}

fn sort_files(files: &mut [File]) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts() {
        let mut v: Vec<File> = [
            ("b.rs", 1),
            ("a.rs", 1),
            ("c.md", 2),
            ("z.rs", 9),
            ("LICENSE", 5),
        ]
        .map(|(n, size)| File {
            name: n.into(),
            size,
        })
        .into();
        sort_files(&mut v);
        let names: Vec<_> = v.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["LICENSE", "c.md", "z.rs", "a.rs", "b.rs"]);
    }
}
