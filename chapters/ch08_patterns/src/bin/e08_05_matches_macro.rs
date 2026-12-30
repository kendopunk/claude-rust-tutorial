//! # 8.5: Yes/no questions about patterns
//!
//! **Implement: replace each `todo!()`**
//!
//! Count the tokens that are operators, and check for a number in the range `0..10`. Use
//! `matches!`.
//!
//! ## Hints
//!
//! 1. `matches!(value, pattern if guard)` evaluates to a `bool`.
//! 2. A range is allowed inside a variant's pattern.
//!
//! Check: `cargo ex 8 5`   Run `main`: `cargo ex run 8 5`

enum Token {
    Number(i64),
    Op(char),
    Paren(char),
}

fn operator_count(tokens: &[Token]) -> usize {
    todo!()
}

fn has_single_digit(tokens: &[Token]) -> bool {
    todo!()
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
