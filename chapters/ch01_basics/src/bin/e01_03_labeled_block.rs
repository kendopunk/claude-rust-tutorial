//! # 1.3: Breaking out of a labeled block
//!
//! **Implement: replace each `todo!()`**
//!
//! Classify a password using a *labeled block* (`'check: { ... }`) that you leave early with a
//! value. Rules, first match wins:
//! - shorter than 8 bytes: `"too short"`
//! - no ASCII digit: `"needs a digit"`
//! - no ASCII uppercase letter: `"needs an uppercase letter"`
//! - otherwise: `"ok"`
//!
//! The result must be prefixed with `"password: "` in exactly one place, so an early `return`
//! from the function won't do.
//!
//! ## Hints
//!
//! 1. `break 'label value` works on plain blocks, not only on loops.
//! 2. Bind the whole labeled block to a variable, then format once.
//!
//! Check: `cargo ex 1 3`   Run `main`: `cargo ex run 1 3`

fn check_password(pw: &str) -> String {
    let result = 'block: {
        if pw.len() < 8 {
            break 'block String::from("too short");
        } else if !pw.chars().any(|c| c.is_ascii_digit()) {
            break 'block String::from("needs a digit");
        } else if !pw.chars().any(|c| c.is_uppercase()) {
            break 'block String::from("needs an uppercase letter");
        } else {
            String::from("ok")
        }
    };

    format!("password: {}", result)
}

fn main() {
    let r1 = check_password("foobarbaz");
    dbg!(r1);
    let r2 = check_password("Fred1234");
    dbg!(r2);
    let r3 = check_password("HowdyDoody");
    dbg!(r3);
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
