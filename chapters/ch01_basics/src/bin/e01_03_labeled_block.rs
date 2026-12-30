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
    todo!()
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
