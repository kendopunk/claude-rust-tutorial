//! # 6.2: Range syntax and its limits
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! For each expression on `v = [10, 20, 30, 40, 50]`, predict the resulting slice, or `None` if
//! it's out of bounds.
//!
//! ## Hints
//!
//! 1. How many elements does `a..b` contain?
//! 2. Is an index equal to the length allowed as the *start* of a range?
//!
//! Check: `cargo ex 6 2`   Run `main`: `cargo ex run 6 2`

const R1_3: Option<&[i32]> = Some(&[-1]);
const TO_EQ_2: Option<&[i32]> = Some(&[-1]);
const FROM_5: Option<&[i32]> = Some(&[-1]);
const FROM_6: Option<&[i32]> = Some(&[-1]);
const R3_9: Option<&[i32]> = Some(&[-1]);

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictions() {
        let v = [10, 20, 30, 40, 50];
        assert!(v.get(1..3) == R1_3, "v.get(1..3)");
        assert!(v.get(..=2) == TO_EQ_2, "v.get(..=2)");
        assert!(v.get(5..) == FROM_5, "v.get(5..)");
        assert!(v.get(6..) == FROM_6, "v.get(6..)");
        assert!(v.get(3..9) == R3_9, "v.get(3..9)");
    }
}
