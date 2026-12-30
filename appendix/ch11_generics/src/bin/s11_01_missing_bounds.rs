//! # Answer 11.1: Asking for what you need
//!
//! ## Why
//!
//! `>` needs `PartialOrd` (`Ord` would exclude floats), and `{}` needs `Display`. Bounds are a
//! contract: the body may use only what the bounds promise, so errors appear in the function,
//! not at the caller.

fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

fn bracketed<T: std::fmt::Display>(items: &[T]) -> String {
    items.iter().map(|i| format!("[{i}]")).collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_largest() {
        assert_eq!(largest(&[1.5, 9.25, 3.0]), Some(&9.25));
        assert_eq!(
            largest(&["b".to_string(), "c".to_string()]),
            Some(&"c".to_string())
        );
        assert_eq!(largest::<u8>(&[]), None);
    }
    #[test]
    fn brackets() {
        assert_eq!(bracketed(&[1, 2]), "[1][2]");
    }
}
