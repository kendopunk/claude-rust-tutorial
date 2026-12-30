//! # 10.15: Putting it together
//!
//! **Implement: replace each `todo!()`**
//!
//! Parse a small config format: `key = value` lines, with blank lines and lines starting with
//! `#` ignored. Keys must not repeat. Every error carries its 1-based line number.
//!
//! ## Hints
//!
//! 1. Number the lines *before* filtering any out.
//! 2. The value `insert` returns tells you about duplicates.
//!
//! Check: `cargo ex 10 15`   Run `main`: `cargo ex run 10 15`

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
