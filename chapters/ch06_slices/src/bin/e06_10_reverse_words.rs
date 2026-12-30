//! # 6.10: In-place algorithms
//!
//! **Implement: replace each `todo!()`**
//!
//! Reverse the order of words in a byte slice, in place: `b"the sky is"` becomes `b"is sky
//! the"`. Words are separated by single spaces. Allocate nothing.
//!
//! ## Hints
//!
//! 1. Reverse the whole slice first. What does each word look like now?
//! 2. `split_mut` hands out mutable subslices between separators.
//!
//! Check: `cargo ex 6 10`   Run `main`: `cargo ex run 6 10`

fn reverse_words(text: &mut [u8]) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverses() {
        let mut t = *b"the sky is blue";
        reverse_words(&mut t);
        assert_eq!(&t, b"blue is sky the");
        let mut one = *b"word";
        reverse_words(&mut one);
        assert_eq!(&one, b"word");
        reverse_words(&mut []);
    }
}
