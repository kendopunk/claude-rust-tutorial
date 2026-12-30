//! # 2.10: Packing bits
//!
//! **Implement: replace each `todo!()`**
//!
//! Pack three color channels into a `u32` as `0x00RRGGBB`, and unpack them again.
//!
//! ## Hints
//!
//! 1. Widen each channel before shifting. What happens to a `u8` shifted left by 16?
//! 2. When unpacking, shift down first; a narrowing cast then discards the high bits.
//!
//! Check: `cargo ex 2 10`   Run `main`: `cargo ex run 2 10`

fn pack(r: u8, g: u8, b: u8) -> u32 {
    todo!()
}

fn unpack(rgb: u32) -> (u8, u8, u8) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs() {
        assert_eq!(pack(0xAB, 0xCD, 0xEF), 0xABCDEF);
    }
    #[test]
    fn round_trips() {
        assert_eq!(unpack(pack(1, 2, 3)), (1, 2, 3));
        assert_eq!(unpack(0xFF102030), (0x10, 0x20, 0x30));
    }
}
