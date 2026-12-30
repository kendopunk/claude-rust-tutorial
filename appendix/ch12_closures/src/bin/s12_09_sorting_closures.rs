//! # Answer 12.9: Closures as sort keys
//!
//! ## Why
//!
//! `sort_by_key` can't return a key that borrows from the element, because the key type may not
//! depend on the reference's lifetime. `sort_by` with `then_with` has no such limit.

#[derive(Debug, Clone, PartialEq)]
struct File {
    name: String,
    size: u64,
}

fn extension(name: &str) -> Option<&str> {
    name.rsplit_once('.').map(|(_, ext)| ext)
}

fn sort_files(files: &mut [File]) {
    files.sort_by(|a, b| {
        extension(&a.name)
            .cmp(&extension(&b.name))
            .then_with(|| b.size.cmp(&a.size))
            .then_with(|| a.name.cmp(&b.name))
    });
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
