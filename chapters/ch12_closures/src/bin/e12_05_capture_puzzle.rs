//! # 12.5: When is a variable captured?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict `(from_closure, outside)` for each function.
//!
//! ## Hints
//!
//! 1. `move` copies a `Copy` value *at the moment the closure is created*.
//! 2. Without `move`, the closure works on the original.
//!
//! Check: `cargo ex 12 5`   Run `main`: `cargo ex run 12 5`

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

const BY_REF: (i32, i32) = (0, 0);
const BY_MOVE: (i32, i32) = (0, 0);
const CREATED_EARLY: (i32, i32) = (0, 0);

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
