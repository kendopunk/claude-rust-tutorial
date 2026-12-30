//! # Answer 10.6: Any error will do
//!
//! ## Why
//!
//! `Box<dyn Error>` is convenient in applications, prototypes and tests. The price is that
//! callers can only inspect it by downcasting, so libraries usually prefer an enum.
//! `anyhow::Error` is a polished version of the same idea.

use std::error::Error;

fn parse_person(text: &str) -> Result<(String, u32), Box<dyn Error>> {
    let (name, age) = text.split_once(':').ok_or("expected name:age")?;
    let age: u32 = age.parse()?;
    if age > 150 {
        return Err(format!("implausible age {age}").into());
    }
    Ok((name.to_string(), age))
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
