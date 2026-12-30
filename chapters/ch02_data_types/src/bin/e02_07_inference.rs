//! # 2.7: When inference needs help
//!
//! **Fix it: this file does not compile yet**
//!
//! The compiler can't work out some types here. Add the minimum annotations. Try to use a
//! turbofish (`::<>`) at least once.
//!
//! ## Hints
//!
//! 1. `parse` can produce many types; something has to pin one down.
//! 2. For `collect`, you can name the container and leave the element type as `_`.
//!
//! Check: `cargo ex 2 7`   Run `main`: `cargo ex run 2 7`

fn sum_text(a: &str, b: &str) -> String {
    let total = a.parse().unwrap() + b.parse().unwrap();
    total.to_string()
}

fn distinct_lengths(words: &[&str]) -> usize {
    let mut lengths = words.iter().map(|w| w.len()).collect();
    lengths.sort();
    lengths.dedup();
    lengths.len()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_text("40", "-2"), "38");
    }
    #[test]
    fn lengths() {
        assert_eq!(distinct_lengths(&["a", "bb", "c", "dd", "eee"]), 3);
    }
}
