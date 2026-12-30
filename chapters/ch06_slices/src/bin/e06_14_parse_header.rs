//! # 6.14: Reading binary data
//!
//! **Implement: replace each `todo!()`**
//!
//! Parse a header: magic bytes `b"RS"`, a version byte, a big-endian `u16` length, then exactly
//! that many payload bytes. Trailing bytes are allowed. Return `None` for anything invalid or
//! truncated; never panic.
//!
//! ## Hints
//!
//! 1. `split_first_chunk::<N>()` splits off an array of known size.
//! 2. Array patterns can contain literals, and `u16::from_be_bytes` takes a `[u8; 2]`.
//!
//! Check: `cargo ex 6 14`   Run `main`: `cargo ex run 6 14`

#[derive(Debug, PartialEq)]
struct Packet<'a> {
    version: u8,
    payload: &'a [u8],
}

fn parse(data: &[u8]) -> Option<Packet<'_>> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid() {
        assert_eq!(
            parse(b"RS\x01\x00\x03abcXX"),
            Some(Packet {
                version: 1,
                payload: b"abc"
            })
        );
        assert_eq!(
            parse(b"RS\x07\x00\x00"),
            Some(Packet {
                version: 7,
                payload: b""
            })
        );
    }
    #[test]
    fn invalid() {
        for bad in [
            &b""[..],
            b"RS",
            b"XX\x01\x00\x00",
            b"RS\x01\x00\x04abc",
            b"RS\x01\x01\x00abc",
        ] {
            assert_eq!(parse(bad), None, "input {bad:?}");
        }
    }
}
