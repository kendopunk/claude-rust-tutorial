//! # Answer 1.2: Shadowing and scope
//!
//! ## Why
//!
//! Inside the block, `let x = x * 10` makes a new binding (50) that shadows the outer one and
//! vanishes at the closing brace. `y = x` assigns to the *outer* `y`, so `y` keeps 50. After
//! the block, `x` is the outer 5 again, and the last `let` shadows it with 5 + 1. Result: (6,
//! 50).

fn puzzle() -> (i32, i32) {
    let x = 5;
    let mut y = 1;
    {
        let x = x * 10;
        y = x;
        let y = 0;
        let _ = y;
    }
    let x = x + 1;
    (x, y)
}

const ANSWER: (i32, i32) = (6, 50);

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prediction() {
        assert!(puzzle() == ANSWER, "not quite: trace each binding again");
    }
}
