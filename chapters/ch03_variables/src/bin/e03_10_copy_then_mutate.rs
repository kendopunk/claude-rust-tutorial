//! # 3.10: Assignment copies, or does it?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict the final value of `a` in each function.
//!
//! ## Hints
//!
//! 1. Arrays of `Copy` elements are themselves `Copy`.
//! 2. In which function is there really only one array?
//!
//! Check: `cargo ex 3 10`   Run `main`: `cargo ex run 3 10`

fn assigned() -> [i32; 3] {
    let a = [1, 2, 3];
    let mut b = a;
    b[0] = 9;
    a
}

fn through_ref() -> [i32; 3] {
    let mut a = [1, 2, 3];
    let b = &mut a;
    b[0] = 9;
    a
}

fn loop_copy() -> [i32; 3] {
    let a = [1, 2, 3];
    for mut x in a {
        x *= 10;
    }
    a
}

const ASSIGNED: [i32; 3] = [0; 3];
const THROUGH_REF: [i32; 3] = [0; 3];
const LOOP_COPY: [i32; 3] = [0; 3];

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictions() {
        assert!(assigned() == ASSIGNED, "assigned()");
        assert!(through_ref() == THROUGH_REF, "through_ref()");
        assert!(loop_copy() == LOOP_COPY, "loop_copy()");
    }
}
