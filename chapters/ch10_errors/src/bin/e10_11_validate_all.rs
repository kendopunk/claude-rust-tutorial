//! # 10.11: Reporting every problem at once
//!
//! **Implement: replace each `todo!()`**
//!
//! Validate a sign-up form and report *all* the problems, in this order: name empty
//! (`EmptyName`), age not a number (`BadAge` with the text) or under 18 (`TooYoung`), password
//! shorter than 8 characters (`ShortPassword`).
//!
//! ## Hints
//!
//! 1. `?` stops at the first problem, so push into a `Vec` instead.
//! 2. At the end, return `Ok` only if the vector is empty. You still need the parsed age then.
//!
//! Check: `cargo ex 10 11`   Run `main`: `cargo ex run 10 11`

#[derive(Debug, PartialEq)]
enum Problem {
    EmptyName,
    BadAge(String),
    TooYoung,
    ShortPassword,
}

#[derive(Debug, PartialEq)]
struct User {
    name: String,
    age: u8,
}

fn validate(name: &str, age: &str, password: &str) -> Result<User, Vec<Problem>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use Problem::*;
    #[test]
    fn valid() {
        assert_eq!(
            validate("Ann", "18", "12345678"),
            Ok(User {
                name: "Ann".into(),
                age: 18
            })
        );
    }
    #[test]
    fn reports_everything() {
        assert_eq!(
            validate("", "x", "short"),
            Err(vec![EmptyName, BadAge("x".into()), ShortPassword])
        );
        assert_eq!(validate("Bo", "17", "12345678"), Err(vec![TooYoung]));
    }
}
