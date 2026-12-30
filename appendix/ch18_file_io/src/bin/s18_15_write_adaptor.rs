//! # Answer 18.15: Your own Write adaptor
//!
//! ## Why
//!
//! Only the first `n` bytes that the inner writer accepted may be counted, as the caller will
//! offer the rest again. `write_all` and `write!` are default methods built on `write`, so they
//! work automatically.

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
        let n = self.inner.write(buf)?;
        self.bytes += n;
        self.lines += buf[..n].iter().filter(|&&b| b == b'\n').count();
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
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
