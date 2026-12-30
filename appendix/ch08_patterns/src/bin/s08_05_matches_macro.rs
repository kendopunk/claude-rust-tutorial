//! # Answer 8.5: Yes/no questions about patterns
//!
//! ## Why
//!
//! `matches!` is shorthand for `match x { pat => true, _ => false }`. It's handy in `filter`
//! and `any`, and it means you don't need `PartialEq` on the enum.

enum Token {
    Number(i64),
    Op(char),
    Paren(char),
}

fn operator_count(tokens: &[Token]) -> usize {
    tokens.iter().filter(|t| matches!(t, Token::Op(_))).count()
}

fn has_single_digit(tokens: &[Token]) -> bool {
    tokens.iter().any(|t| matches!(t, Token::Number(0..10)))
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let t = [
            Token::Number(12),
            Token::Op('+'),
            Token::Paren('('),
            Token::Op('-'),
        ];
        assert_eq!(operator_count(&t), 2);
        assert!(!has_single_digit(&t));
        assert!(has_single_digit(&[Token::Number(9)]));
        assert!(!has_single_digit(&[Token::Number(-1), Token::Number(10)]));
    }
}
