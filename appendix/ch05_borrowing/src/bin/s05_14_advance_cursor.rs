//! # Answer 5.14: A reference to a reference
//!
//! ## Why
//!
//! `*input` is a `&'a str`, which is `Copy`, so it can be read out and replaced freely. The
//! result carries `'a`, so words remain valid while the cursor keeps moving.

fn next_word<'a>(input: &mut &'a str) -> Option<&'a str> {
    let text = input.trim_start();
    if text.is_empty() {
        *input = text;
        return None;
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    let (word, rest) = text.split_at(end);
    *input = rest;
    Some(word)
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
