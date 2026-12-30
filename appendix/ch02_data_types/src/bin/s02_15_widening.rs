//! # Answer 2.15: Mixing integer widths
//!
//! ## Why
//!
//! `u64::from(blocks) * u64::from(block_size)` multiplies at 64 bits, so it can't overflow.
//! Multiplying first and widening afterwards would overflow at 32 bits. Unlike `as`,
//! `u64::from` stops compiling if someone later makes the source type too wide.

fn file_size(blocks: u32, block_size: u32, header: u8) -> u64 {
    u64::from(blocks) * u64::from(block_size) + u64::from(header)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(file_size(2, 512, 16), 1040);
    }
    #[test]
    fn large() {
        assert_eq!(file_size(4_000_000, 4096, 1), 16_384_000_001);
    }
}
