//! # Answer 2.7: When inference needs help
//!
//! ## Why
//!
//! `parse` and `collect` are generic in their *return* type, so inference needs an anchor: a
//! turbofish, a `let` annotation or a constraining use. `Vec<_>` fixes the container and lets
//! the compiler infer the element.

fn sum_text(a: &str, b: &str) -> String {
    let total = a.parse::<i32>().unwrap() + b.parse::<i32>().unwrap();
    total.to_string()
}

fn distinct_lengths(words: &[&str]) -> usize {
    let mut lengths: Vec<_> = words.iter().map(|w| w.len()).collect();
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
