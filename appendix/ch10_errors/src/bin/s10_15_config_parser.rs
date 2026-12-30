//! # Answer 10.15: Putting it together
//!
//! ## Why
//!
//! Each failure is a variant, and the line number is attached in one place through a small
//! wrapper struct. Enumerating before filtering keeps the numbering true to the file.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
enum Kind {
    MissingEquals,
    EmptyKey,
    Duplicate(String),
}

#[derive(Debug, PartialEq)]
struct ConfigError {
    line: usize,
    kind: Kind,
}

fn parse(text: &str) -> Result<BTreeMap<String, String>, ConfigError> {
    let mut config = BTreeMap::new();
    for (i, raw) in text.lines().enumerate() {
        let fail = |kind| ConfigError { line: i + 1, kind };
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| fail(Kind::MissingEquals))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(fail(Kind::EmptyKey));
        }
        if config
            .insert(key.to_string(), value.trim().to_string())
            .is_some()
        {
            return Err(fail(Kind::Duplicate(key.to_string())));
        }
    }
    Ok(config)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let c = parse("# demo\nhost = example.org\n\n  url=a=b \n").unwrap();
        assert_eq!(
            c,
            BTreeMap::from([
                ("host".into(), "example.org".into()),
                ("url".into(), "a=b".into())
            ])
        );
    }
    #[test]
    fn reports_lines() {
        let err = |t| parse(t).unwrap_err();
        assert_eq!(
            err("a=1\n\noops"),
            ConfigError {
                line: 3,
                kind: Kind::MissingEquals
            }
        );
        assert_eq!(
            err(" = 1"),
            ConfigError {
                line: 1,
                kind: Kind::EmptyKey
            }
        );
        assert_eq!(
            err("a=1\n#\na=2"),
            ConfigError {
                line: 3,
                kind: Kind::Duplicate("a".into())
            }
        );
    }
}
