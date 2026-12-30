//! # 7.4: Parse, don't validate
//!
//! **Implement: replace each `todo!()`**
//!
//! An `Email` value should be proof that validation has happened. Accept a string if it has
//! exactly one `@`, a non-empty local part, and a domain that contains a dot but doesn't start
//! or end with one. Normalize the domain to lowercase.
//!
//! ## Hints
//!
//! 1. `split_once` splits at the first `@`. How do you detect a second one?
//! 2. The field is private to the module, so `parse` is the only way in.
//!
//! Check: `cargo ex 7 4`   Run `main`: `cargo ex run 7 4`

mod email {
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Email(String);

    impl Email {
        pub fn parse(text: &str) -> Option<Email> {
            todo!()
        }

        pub fn as_str(&self) -> &str {
            todo!()
        }
    }
}

use email::Email;

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid() {
        assert_eq!(
            Email::parse("Ann@Example.COM").unwrap().as_str(),
            "Ann@example.com"
        );
    }
    #[test]
    fn invalid() {
        for bad in ["", "a", "@b.c", "a@b", "a@.b", "a@b.", "a@b@c.d"] {
            assert_eq!(Email::parse(bad), None, "input {bad:?}");
        }
    }
}
