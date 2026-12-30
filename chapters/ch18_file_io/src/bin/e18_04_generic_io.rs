//! # 18.4: I/O you can test without files
//!
//! **Implement: replace each `todo!()`**
//!
//! Copy lines from `input` to `output`, prefixed with a right-aligned line number of width 4
//! and a space, and skipping blank lines (which still count). Return the number of lines
//! written.
//!
//! ## Hints
//!
//! 1. `impl BufRead` and `impl Write` accept files, stdin and stdout, sockets and in-memory
//!    buffers.
//! 2. `&[u8]` implements `BufRead`, and `Vec<u8>` implements `Write`.
//!
//! Check: `cargo ex 18 4`   Run `main`: `cargo ex run 18 4`

use std::io::{self, BufRead, Write};

fn number_lines(input: impl BufRead, mut output: impl Write) -> io::Result<usize> {
    todo!()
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
