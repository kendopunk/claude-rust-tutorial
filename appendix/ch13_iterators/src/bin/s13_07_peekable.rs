//! # Answer 13.7: Looking ahead
//!
//! ## Why
//!
//! `next_if(|c| c.is_ascii_digit())` only takes a character if it matches, so the one after the
//! number stays for the next round. `take_while` would swallow it.

#[derive(Debug, PartialEq)]
enum Token {
    Num(u64),
    Sym(char),
}

/// Assume that numbers fit in a `u64`.
fn tokenize(text: &str) -> Result<Vec<Token>, char> {
    let mut chars = text.chars().peekable();
    let mut tokens = vec![];
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {}
            '+' | '-' | '*' | '/' | '(' | ')' => tokens.push(Token::Sym(c)),
            '0'..='9' => {
                let mut value = u64::from(c as u8 - b'0');
                while let Some(d) = chars.next_if(char::is_ascii_digit) {
                    value = value * 10 + u64::from(d as u8 - b'0');
                }
                tokens.push(Token::Num(value));
            }
            other => return Err(other),
        }
    }
    Ok(tokens)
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
