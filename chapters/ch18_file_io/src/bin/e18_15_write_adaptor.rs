//! # 18.15: Your own Write adaptor
//!
//! **Implement: replace each `todo!()`**
//!
//! Write a wrapper that counts the bytes written and the newlines while passing everything
//! through to an inner writer.
//!
//! ## Hints
//!
//! 1. `write` may accept only *part* of the buffer. How many bytes should you count?
//! 2. `flush` has to be passed on.
//!
//! Check: `cargo ex 18 15`   Run `main`: `cargo ex run 18 15`

use std::io::{self, Write};

struct Counting<W> {
    inner: W,
    bytes: usize,
    lines: usize,
}

impl<W: Write> Counting<W> {
    fn new(inner: W) -> Self {
        Counting {
            inner,
            bytes: 0,
            lines: 0,
        }
    }
}

impl<W: Write> Write for Counting<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        todo!()
    }

    fn flush(&mut self) -> io::Result<()> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Accepts at most three bytes at a time.
    struct Slow(Vec<u8>);
    impl Write for Slow {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let n = buf.len().min(3);
            self.0.extend_from_slice(&buf[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    #[test]
    fn counts_partial_writes() {
        let mut w = Counting::new(Slow(vec![]));
        writeln!(w, "hello world").unwrap();
        w.write_all(b"\n\n").unwrap();
        w.flush().unwrap();
        assert_eq!((w.bytes, w.lines), (14, 3));
        assert_eq!(w.inner.0, b"hello world\n\n\n");
    }
}
