//! # Answer 6.5: Recursion on both ends
//!
//! ## Why
//!
//! `[first, middle @ .., last]` matches slices of length two or more. The remaining lengths, 0
//! and 1, are trivially palindromes and fall through.

fn is_palindrome<T: PartialEq>(items: &[T]) -> bool {
    match items {
        [first, middle @ .., last] => first == last && is_palindrome(middle),
        _ => true,
    }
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
