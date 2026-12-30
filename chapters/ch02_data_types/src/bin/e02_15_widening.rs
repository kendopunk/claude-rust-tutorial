//! # 2.15: Mixing integer widths
//!
//! **Fix it: this file does not compile yet**
//!
//! Rust never converts between integer types implicitly. Fix `file_size` so the result is right
//! even for large inputs, using only conversions that can't lose data (no `as`).
//!
//! ## Hints
//!
//! 1. Convert *before* multiplying. What is the largest product of two `u32`s?
//! 2. Lossless widening goes through `From`.
//!
//! Check: `cargo ex 2 15`   Run `main`: `cargo ex run 2 15`

fn file_size(blocks: u32, block_size: u32, header: u8) -> u64 {
    blocks * block_size + header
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
