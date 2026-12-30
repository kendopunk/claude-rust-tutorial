//! # Answer 17.15: Exporting what you found
//!
//! ## Why
//!
//! Escaping is the part people get wrong by hand, and scraped text contains every special
//! character sooner or later. In real projects, use the `csv` crate, which also integrates with
//! serde.

use std::borrow::Cow;
use std::io::{self, Write};

fn write_csv(out: &mut impl Write, rows: &[Vec<&str>]) -> io::Result<()> {
    fn quoted(field: &str) -> Cow<'_, str> {
        if field.contains([',', '"', '\n', '\r']) {
            Cow::Owned(format!("\"{}\"", field.replace('"', "\"\"")))
        } else {
            Cow::Borrowed(field)
        }
    }
    for row in rows {
        let fields: Vec<_> = row.iter().map(|f| quoted(f)).collect();
        writeln!(out, "{}", fields.join(","))?;
    }
    Ok(())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes() {
        let mut out = vec![];
        write_csv(
            &mut out,
            &[
                vec!["name", "note"],
                vec!["Lamp, big", "the \"best\""],
                vec!["a\nb", ""],
            ],
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "name,note\n\"Lamp, big\",\"the \"\"best\"\"\"\n\"a\nb\",\n"
        );
    }
}
