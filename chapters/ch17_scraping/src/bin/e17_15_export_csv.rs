//! # 17.15: Exporting what you found
//!
//! **Implement: replace each `todo!()`**
//!
//! Write records as CSV according to RFC 4180: fields containing a comma, a quote or a line
//! break are quoted, and quotes inside them are doubled. Lines end with `\n` here. Write to any
//! `Write`.
//!
//! ## Hints
//!
//! 1. Write a helper that quotes a single field only if needed. `Cow` from chapter 14 fits
//!    well.
//! 2. `&mut Vec<u8>` implements `Write`, which is what the test uses.
//!
//! Check: `cargo ex 17 15`   Run `main`: `cargo ex run 17 15`

use std::borrow::Cow;
use std::io::{self, Write};

fn write_csv(out: &mut impl Write, rows: &[Vec<&str>]) -> io::Result<()> {
    todo!()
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
