//! # 2.2: What does `as` really do?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict each cast. `as` never panics, but it may surprise you.
//!
//! ## Hints
//!
//! 1. Integer to narrower integer keeps the low bits. Same-width signed/unsigned casts
//!    reinterpret them.
//! 2. Float to integer behaves differently from integer to integer when the value is out of
//!    range.
//!
//! Check: `cargo ex 2 2`   Run `main`: `cargo ex run 2 2`

const INT_300_AS_U8: u8 = 0;
const NEG_1_I8_AS_U8: u8 = 0;
const NEG_1_I8_AS_U32: u32 = 0;
const F_NEG_3_99_AS_I32: i32 = 0;
const F_300_AS_U8: u8 = 0;
const NAN_AS_I32: i32 = -1;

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
