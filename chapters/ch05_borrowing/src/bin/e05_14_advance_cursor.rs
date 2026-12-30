//! # 5.14: A reference to a reference
//!
//! **Implement: replace each `todo!()`**
//!
//! Split the next whitespace-separated word off the front of `*input`, advancing `*input` past
//! it. Return `None` when only whitespace is left. This is the core of many hand-written
//! parsers.
//!
//! ## Hints
//!
//! 1. Distinguish the two lifetimes: the word borrows from the *text*, not from the `&mut`.
//! 2. `str::find` accepts `char::is_whitespace`; `split_at` gives both halves.
//!
//! Check: `cargo ex 5 14`   Run `main`: `cargo ex run 5 14`

fn next_word<'a>(input: &mut &'a str) -> Option<&'a str> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_words() {
        let mut cursor = "  let x\t= 5 ";
        let first = next_word(&mut cursor);
        let second = next_word(&mut cursor);
        assert_eq!((first, second), (Some("let"), Some("x")));
        assert_eq!(cursor, "\t= 5 ");
        assert_eq!(next_word(&mut cursor), Some("="));
        assert_eq!(next_word(&mut cursor), Some("5"));
        assert_eq!(next_word(&mut cursor), None);
        assert_eq!(next_word(&mut cursor), None);
    }
}
