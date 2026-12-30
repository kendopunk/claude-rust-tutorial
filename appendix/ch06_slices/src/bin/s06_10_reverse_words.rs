//! # Answer 6.10: In-place algorithms
//!
//! ## Why
//!
//! Reversing everything puts the words in the right order but spells them backwards; reversing
//! each word fixes the spelling. `split_mut` yields disjoint `&mut [u8]`s that exclude the
//! separators.

fn reverse_words(text: &mut [u8]) {
    text.reverse();
    for word in text.split_mut(|&b| b == b' ') {
        word.reverse();
    }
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
