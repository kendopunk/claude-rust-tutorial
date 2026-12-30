//! # Answer 18.4: I/O you can test without files
//!
//! ## Why
//!
//! Programming against the traits instead of `File` makes the function reusable and trivially
//! testable. Leave wrapping in `BufReader`/`BufWriter` to the caller.

use std::io::{self, BufRead, Write};

fn number_lines(input: impl BufRead, mut output: impl Write) -> io::Result<usize> {
    let mut written = 0;
    for (i, line) in input.lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        writeln!(output, "{:>4} {line}", i + 1)?;
        written += 1;
    }
    output.flush()?;
    Ok(written)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let mut out = vec![];
        assert_eq!(number_lines("a\n\n b\n".as_bytes(), &mut out).unwrap(), 2);
        assert_eq!(String::from_utf8(out).unwrap(), "   1 a\n   3  b\n");
    }
}
