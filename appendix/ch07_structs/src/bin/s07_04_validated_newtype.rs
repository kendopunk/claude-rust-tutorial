//! # Answer 7.4: Parse, don't validate
//!
//! ## Why
//!
//! With a private field and a validating constructor, any function that takes an `Email` can
//! skip re-checking. This check is deliberately simplistic; real address syntax is far more
//! permissive.

mod email {
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Email(String);

    impl Email {
        pub fn parse(text: &str) -> Option<Email> {
            let (local, domain) = text.split_once('@')?;
            let valid = !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.');
            valid.then(|| Email(format!("{local}@{}", domain.to_lowercase())))
        }

        pub fn as_str(&self) -> &str {
            &self.0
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
