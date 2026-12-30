//! # Answer 8.12: Enums and integers
//!
//! ## Why
//!
//! `#[repr(u8)]` plus explicit discriminants fixes the numbers. An `as` cast from integer to
//! enum isn't allowed, since most bytes would be invalid. Crates such as `num_enum` generate
//! this impl.

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
enum Opcode {
    Nop = 0x00,
    Load = 0x10,
    Store = 0x11,
    Halt = 0xFF,
}

impl TryFrom<u8> for Opcode {
    type Error = u8;
    fn try_from(byte: u8) -> Result<Self, u8> {
        match byte {
            0x00 => Ok(Opcode::Nop),
            0x10 => Ok(Opcode::Load),
            0x11 => Ok(Opcode::Store),
            0xFF => Ok(Opcode::Halt),
            other => Err(other),
        }
    }
}

fn encode(program: &[Opcode]) -> Vec<u8> {
    program.iter().map(|&op| op as u8).collect()
}

/// Fails with the first unknown byte.
fn decode(bytes: &[u8]) -> Result<Vec<Opcode>, u8> {
    bytes.iter().map(|&b| Opcode::try_from(b)).collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use Opcode::*;
    #[test]
    fn round_trips() {
        let program = [Load, Nop, Store, Halt];
        assert_eq!(encode(&program), [0x10, 0, 0x11, 0xFF]);
        assert_eq!(decode(&encode(&program)).unwrap(), program);
    }
    #[test]
    fn unknown() {
        assert_eq!(decode(&[0, 0x42, 0x43]), Err(0x42));
    }
}
