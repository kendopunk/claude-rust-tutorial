//! # Answer 2.10: Packing bits
//!
//! ## Why
//!
//! Shifting must happen at `u32` width, hence `u32::from` first. On the way back, `as u8` keeps
//! only the low byte, which is exactly the mask we want. This is one of the good uses of `as`.

fn pack(r: u8, g: u8, b: u8) -> u32 {
    u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
}

fn unpack(rgb: u32) -> (u8, u8, u8) {
    ((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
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
