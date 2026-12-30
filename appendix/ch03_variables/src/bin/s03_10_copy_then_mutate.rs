//! # Answer 3.10: Assignment copies, or does it?
//!
//! ## Why
//!
//! `let mut b = a` copies the whole array, so writing to `b` leaves `a` alone: [1, 2, 3]. In
//! `through_ref`, `b` refers to `a` itself: [9, 2, 3]. In `loop_copy`, `for mut x in a` binds a
//! copy of each element, so again `a` is untouched.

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

const ASSIGNED: [i32; 3] = [1, 2, 3];
const THROUGH_REF: [i32; 3] = [9, 2, 3];
const LOOP_COPY: [i32; 3] = [1, 2, 3];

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
