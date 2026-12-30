//! # Answer 2.2: What does `as` really do?
//!
//! ## Why
//!
//! 300 = 0x12C, and the low byte is 0x2C = 44. -1i8 is all ones, so as u8 it's 255. -1i8 as u32
//! sign-extends *first* (the source type decides), giving u32::MAX. Float to int truncates
//! toward zero and saturates, and NaN becomes 0.

const INT_300_AS_U8: u8 = 44;
const NEG_1_I8_AS_U8: u8 = 255;
const NEG_1_I8_AS_U32: u32 = u32::MAX;
const F_NEG_3_99_AS_I32: i32 = -3;
const F_300_AS_U8: u8 = 255;
const NAN_AS_I32: i32 = 0;

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_casts() {
        assert!(300i32 as u8 == INT_300_AS_U8, "300i32 as u8");
        assert!(-1i8 as u8 == NEG_1_I8_AS_U8, "-1i8 as u8");
        assert!(-1i8 as u32 == NEG_1_I8_AS_U32, "-1i8 as u32");
    }
    #[test]
    fn float_casts() {
        assert!(-3.99f64 as i32 == F_NEG_3_99_AS_I32, "-3.99 as i32");
        assert!(300.0f64 as u8 == F_300_AS_U8, "300.0 as u8");
        assert!(f64::NAN as i32 == NAN_AS_I32, "NAN as i32");
    }
}
