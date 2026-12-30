//! # Answer 6.2: Range syntax and its limits
//!
//! ## Why
//!
//! `1..3` excludes the end; `..=2` includes it. `5..` is valid and empty, because a range may
//! start *at* the length. `6..` is out of bounds, as is `3..9`. Slicing doesn't clamp as it
//! does in Python. With `v[..]` syntax the `None` cases would panic.

const R1_3: Option<&[i32]> = Some(&[20, 30]);
const TO_EQ_2: Option<&[i32]> = Some(&[10, 20, 30]);
const FROM_5: Option<&[i32]> = Some(&[]);
const FROM_6: Option<&[i32]> = None;
const R3_9: Option<&[i32]> = None;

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
