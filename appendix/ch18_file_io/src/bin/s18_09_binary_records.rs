//! # Answer 18.9: Binary formats
//!
//! ## Why
//!
//! `fill_buf()?.is_empty()` distinguishes a clean end from a truncated record. `to_le_bytes`
//! and `from_le_bytes` make the byte order explicit and portable. Names longer than 255 bytes
//! must be rejected, not cut off silently with `as u8`.

use std::io::{self, BufRead, Read, Write};

#[derive(Debug, PartialEq)]
struct Record {
    id: u32,
    score: f32,
    name: String,
}

fn write_records(out: &mut impl Write, records: &[Record]) -> io::Result<()> {
    for r in records {
        let len = u8::try_from(r.name.len())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        out.write_all(&r.id.to_le_bytes())?;
        out.write_all(&r.score.to_le_bytes())?;
        out.write_all(&[len])?;
        out.write_all(r.name.as_bytes())?;
    }
    Ok(())
}

fn read_records(input: &mut impl BufRead) -> io::Result<Vec<Record>> {
    fn bytes<const N: usize>(input: &mut impl Read) -> io::Result<[u8; N]> {
        let mut buf = [0; N];
        input.read_exact(&mut buf)?;
        Ok(buf)
    }

    let mut records = vec![];
    while !input.fill_buf()?.is_empty() {
        let id = u32::from_le_bytes(bytes(input)?);
        let score = f32::from_le_bytes(bytes(input)?);
        let [len] = bytes(input)?;
        let mut name = vec![0; len.into()];
        input.read_exact(&mut name)?;
        let name =
            String::from_utf8(name).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        records.push(Record { id, score, name });
    }
    Ok(records)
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
