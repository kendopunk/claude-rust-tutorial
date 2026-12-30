//! # 6.5: Recursion on both ends
//!
//! **Implement: replace each `todo!()`**
//!
//! Decide whether a slice reads the same in both directions, recursively, with a slice pattern
//! that takes the first and last elements at once. Make it generic over the element type.
//!
//! ## Hints
//!
//! 1. Where can `..` go in a pattern so that something comes before *and* after it?
//! 2. A match guard can compare the two ends.
//!
//! Check: `cargo ex 6 5`   Run `main`: `cargo ex run 6 5`

fn is_palindrome<T: PartialEq>(items: &[T]) -> bool {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palindromes() {
        assert!(is_palindrome(&[1, 2, 2, 1]));
        assert!(is_palindrome(&["a", "b", "a"]));
        assert!(is_palindrome::<u8>(&[]));
        assert!(!is_palindrome(&[1, 2, 3]));
        assert!(!is_palindrome(b"ab"));
    }
}
