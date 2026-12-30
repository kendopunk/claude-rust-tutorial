//! # Answer 1.3: Breaking out of a labeled block
//!
//! ## Why
//!
//! A labeled block gives you early exit without a helper function or a chain of `else if`.
//! `break 'check value` makes the block evaluate to `value`; falling off the end gives the tail
//! expression. All exits must have the same type.

fn check_password(pw: &str) -> String {
    let verdict = 'check: {
        if pw.len() < 8 {
            break 'check "too short";
        }
        if !pw.chars().any(|c| c.is_ascii_digit()) {
            break 'check "needs a digit";
        }
        if !pw.chars().any(|c| c.is_ascii_uppercase()) {
            break 'check "needs an uppercase letter";
        }
        "ok"
    };
    format!("password: {verdict}")
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts() {
        assert_eq!(check_password("abc"), "password: too short");
        assert_eq!(check_password("abcdefgh"), "password: needs a digit");
        assert_eq!(
            check_password("abcdefg1"),
            "password: needs an uppercase letter"
        );
        assert_eq!(check_password("Abcdefg1"), "password: ok");
    }
}
