//! # Answer 10.11: Reporting every problem at once
//!
//! ## Why
//!
//! Error accumulation suits user-facing validation, where fail-fast makes for annoying retries.
//! `let Some(age) = age` at the end proves to the compiler what we already know, with no
//! `unwrap`.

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
    let mut problems = vec![];
    if name.is_empty() {
        problems.push(Problem::EmptyName);
    }
    let age = match age.parse::<u8>() {
        Ok(age) => {
            if age < 18 {
                problems.push(Problem::TooYoung);
            }
            Some(age)
        }
        Err(_) => {
            problems.push(Problem::BadAge(age.to_string()));
            None
        }
    };
    if password.chars().count() < 8 {
        problems.push(Problem::ShortPassword);
    }
    match age {
        Some(age) if problems.is_empty() => Ok(User {
            name: name.to_string(),
            age,
        }),
        _ => Err(problems),
    }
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
