//! # 8.12: Enums and integers
//!
//! **Implement: replace each `todo!()`**
//!
//! Opcodes arrive as bytes. Convert in both directions, returning the unknown byte as the
//! error.
//!
//! ## Hints
//!
//! 1. Enum to integer is an `as` cast. There's no built-in way back.
//! 2. The variants' values are known, so a match with one arm per variant does it.
//!
//! Check: `cargo ex 8 12`   Run `main`: `cargo ex run 8 12`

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
        todo!()
    }
}

fn encode(program: &[Opcode]) -> Vec<u8> {
    todo!()
}

/// Fails with the first unknown byte.
fn decode(bytes: &[u8]) -> Result<Vec<Opcode>, u8> {
    todo!()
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
