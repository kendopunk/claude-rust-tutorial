//! # Answer 18.8: Seeking
//!
//! ## Why
//!
//! Seeking to before byte 0 is an error, so compute the start with `saturating_sub`. `Read +
//! Seek` as bounds let the test use a `Cursor` instead of a file.

use std::io::{self, Read, Seek, SeekFrom};

fn last_bytes(mut source: impl Read + Seek, n: u64) -> io::Result<Vec<u8>> {
    let len = source.seek(SeekFrom::End(0))?;
    source.seek(SeekFrom::Start(len.saturating_sub(n)))?;
    let mut out = vec![];
    source.read_to_end(&mut out)?;
    Ok(out)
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
