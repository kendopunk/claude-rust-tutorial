//! # 11.1: Asking for what you need
//!
//! **Fix it: this file does not compile yet**
//!
//! Add the *minimal* trait bounds. `largest` must also work for types that aren't `Copy`, so it
//! returns a reference.
//!
//! ## Hints
//!
//! 1. A type parameter can do nothing until a bound says so. Which operations does each body
//!    use?
//! 2. `f64` must work with `largest`, so which comparison trait is out of the question?
//!
//! Check: `cargo ex 11 1`   Run `main`: `cargo ex run 11 1`

fn largest<T>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

fn bracketed<T>(items: &[T]) -> String {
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
