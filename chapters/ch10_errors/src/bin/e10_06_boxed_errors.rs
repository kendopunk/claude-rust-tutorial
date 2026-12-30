//! # 10.6: Any error will do
//!
//! **Implement: replace each `todo!()`**
//!
//! Parse `"name:age"` with `Box<dyn Error>` as the error type, so different errors can be mixed
//! freely. A missing colon gives the message `"expected name:age"`, a bad age keeps the
//! original `ParseIntError`, and an age over 150 gives `"implausible age 200"`.
//!
//! ## Hints
//!
//! 1. `?` boxes any type that implements `Error`.
//! 2. A `&str` or `String` converts into a boxed error with `.into()`.
//!
//! Check: `cargo ex 10 6`   Run `main`: `cargo ex run 10 6`

use std::error::Error;

fn parse_person(text: &str) -> Result<(String, u32), Box<dyn Error>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_person("Ann:41").unwrap(), ("Ann".to_string(), 41));
    }
    #[test]
    fn errors() {
        assert_eq!(
            parse_person("Ann").unwrap_err().to_string(),
            "expected name:age"
        );
        assert_eq!(
            parse_person("Ann:200").unwrap_err().to_string(),
            "implausible age 200"
        );
        assert!(
            parse_person("Ann:x")
                .unwrap_err()
                .is::<std::num::ParseIntError>()
        );
    }
}
