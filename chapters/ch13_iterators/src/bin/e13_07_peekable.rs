//! # 13.7: Looking ahead
//!
//! **Implement: replace each `todo!()`**
//!
//! Tokenize arithmetic such as `"12+(3*45)"` into numbers and single-character symbols,
//! skipping whitespace. Any other character is returned as the error. Allowed symbols:
//! `+-*/()`.
//!
//! ## Hints
//!
//! 1. You know a number is over only when you *see* the next character, without consuming it.
//! 2. `Peekable` has `next_if`, which consumes conditionally.
//!
//! Check: `cargo ex 13 7`   Run `main`: `cargo ex run 13 7`

#[derive(Debug, PartialEq)]
enum Token {
    Num(u64),
    Sym(char),
}

/// Assume that numbers fit in a `u64`.
fn tokenize(text: &str) -> Result<Vec<Token>, char> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use Token::*;
    #[test]
    fn tokenizes() {
        assert_eq!(
            tokenize("12+(3 * 45)").unwrap(),
            [
                Num(12),
                Sym('+'),
                Sym('('),
                Num(3),
                Sym('*'),
                Num(45),
                Sym(')')
            ]
        );
        assert_eq!(tokenize("1 2").unwrap(), [Num(1), Num(2)]);
        assert_eq!(tokenize("1 $ 2"), Err('$'));
    }
}
