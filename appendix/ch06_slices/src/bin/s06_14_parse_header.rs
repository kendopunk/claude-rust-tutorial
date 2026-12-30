//! # Answer 6.14: Reading binary data
//!
//! ## Why
//!
//! `split_first_chunk` returns `Option<(&[u8; N], &[u8])>`, moving the length check into the
//! type. After that the pattern can't go out of bounds. `get(..len)` covers a truncated
//! payload.

#[derive(Debug, PartialEq)]
struct Packet<'a> {
    version: u8,
    payload: &'a [u8],
}

fn parse(data: &[u8]) -> Option<Packet<'_>> {
    let ([b'R', b'S', version, hi, lo], rest) = data.split_first_chunk::<5>()? else {
        return None;
    };
    let len = u16::from_be_bytes([*hi, *lo]) as usize;
    Some(Packet {
        version: *version,
        payload: rest.get(..len)?,
    })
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
