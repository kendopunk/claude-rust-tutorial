//! # Answer 12.5: When is a variable captured?
//!
//! ## Why
//!
//! `by_ref` borrows `x` mutably, so both see 2: (2, 2). `by_move` changes its own copy of an
//! i32; the outer one is untouched: (2, 1). In `created_early` the copy was taken when x was 1,
//! before the later assignment: (1, 10).

fn by_ref() -> (i32, i32) {
    let mut x = 1;
    let mut f = || {
        x += 1;
        x
    };
    let inside = f();
    (inside, x)
}

fn by_move() -> (i32, i32) {
    let mut x = 1;
    let mut f = move || {
        x += 1;
        x
    };
    let inside = f();
    (inside, x)
}

fn created_early() -> (i32, i32) {
    let mut x = 1;
    let f = move || x;
    x = 10;
    (f(), x)
}

const BY_REF: (i32, i32) = (2, 2);
const BY_MOVE: (i32, i32) = (2, 1);
const CREATED_EARLY: (i32, i32) = (1, 10);

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictions() {
        assert!(by_ref() == BY_REF, "by_ref()");
        assert!(by_move() == BY_MOVE, "by_move()");
        assert!(created_early() == CREATED_EARLY, "created_early()");
    }
}
