//! # 18.9: Binary formats
//!
//! **Implement: replace each `todo!()`**
//!
//! Write and read records in a binary format: a `u32` id and an `f32` score (little-endian),
//! and a name as a `u8` length followed by UTF-8 bytes. The records follow one another until
//! the end of the file. A truncated record is an error.
//!
//! ## Hints
//!
//! 1. `read_exact` fills an array or fails with `UnexpectedEof`.
//! 2. At a record boundary the end of the data is normal, but in the middle of a record it
//!    isn't. `BufRead::fill_buf` lets you peek.
//!
//! Check: `cargo ex 18 9`   Run `main`: `cargo ex run 18 9`

use std::io::{self, BufRead, Read, Write};

#[derive(Debug, PartialEq)]
struct Record {
    id: u32,
    score: f32,
    name: String,
}

fn write_records(out: &mut impl Write, records: &[Record]) -> io::Result<()> {
    todo!()
}

fn read_records(input: &mut impl BufRead) -> io::Result<Vec<Record>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Record> {
        vec![
            Record {
                id: 1,
                score: 0.5,
                name: "zoë".into(),
            },
            Record {
                id: 0xAABB,
                score: -2.0,
                name: "".into(),
            },
        ]
    }
    #[test]
    fn layout() {
        let mut out = vec![];
        write_records(&mut out, &sample()).unwrap();
        assert_eq!(out[..9], [1, 0, 0, 0, 0, 0, 0, 0x3F, 4]);
        assert_eq!(out[13..15], [0xBB, 0xAA]);
    }
    #[test]
    fn round_trip() {
        let mut out = vec![];
        write_records(&mut out, &sample()).unwrap();
        assert_eq!(read_records(&mut out.as_slice()).unwrap(), sample());
        assert_eq!(
            read_records(&mut &out[..out.len() - 1]).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }
    #[test]
    fn rejects_long_names() {
        let r = Record {
            id: 1,
            score: 0.0,
            name: "x".repeat(256),
        };
        assert!(write_records(&mut vec![], &[r]).is_err());
    }
}
