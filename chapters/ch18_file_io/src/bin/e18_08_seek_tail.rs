//! # 18.8: Seeking
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the last `n` bytes of a file (or all of it, if it's shorter) without reading the
//! rest.
//!
//! ## Hints
//!
//! 1. `SeekFrom::End` takes a *signed* offset. What happens if you seek to before the start?
//! 2. Find out the length first, for example with `seek(SeekFrom::End(0))`.
//!
//! Check: `cargo ex 18 8`   Run `main`: `cargo ex run 18 8`

use std::io::{self, Read, Seek, SeekFrom};

fn last_bytes(mut source: impl Read + Seek, n: u64) -> io::Result<Vec<u8>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::{Cursor, Write};
    #[test]
    fn in_memory() {
        assert_eq!(
            last_bytes(Cursor::new(b"hello world"), 5).unwrap(),
            b"world"
        );
        assert_eq!(last_bytes(Cursor::new(b"hi"), 5).unwrap(), b"hi");
        assert!(last_bytes(Cursor::new(b""), 5).unwrap().is_empty());
    }
    #[test]
    fn real_file() {
        let mut f = tempfile::tempfile().unwrap();
        f.write_all(b"abcdef").unwrap();
        assert_eq!(last_bytes(&f, 2).unwrap(), b"ef");
    }
}
