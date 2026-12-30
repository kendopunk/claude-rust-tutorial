//! # 3.2: Shadowing or mutating?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Two loops that look alike. Predict what each function returns.
//!
//! ## Hints
//!
//! 1. How long does a binding made inside a loop body live?
//!
//! Check: `cargo ex 3 2`   Run `main`: `cargo ex run 3 2`

fn shadowing() -> i32 {
    let total = 0;
    for i in 1..=3 {
        let total = total + i;
    }
    total
}

fn mutating() -> i32 {
    let mut total = 0;
    for i in 1..=3 {
        total += i;
    }
    total
}

const SHADOWING: i32 = -1;
const MUTATING: i32 = -1;

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictions() {
        assert!(shadowing() == SHADOWING, "shadowing()");
        assert!(mutating() == MUTATING, "mutating()");
    }
}
