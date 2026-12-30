//! # Answer 1.2: Shadowing and scope
//!
//! ## What is shadowing?
//!
//! Shadowing means declaring a new variable with the same name as an existing one:
//!
//! ```text
//! let x = 5;
//! let x = x + 1; // a new variable, also called `x`; from here on, `x` means 6
//! ```
//!
//! - `let` creates a *new* variable. The old one isn't changed, only hidden behind the new one.
//! - It lasts until the end of the scope. If you shadow inside a `{ ... }` block, the outer
//!   variable is visible again, unchanged, after the closing brace.
//! - It isn't the same as `mut`. Without `let`, `x = 6` changes the existing variable, which must
//!   be declared `mut`, and the change is still there after the block ends.
//! - Because it's a new variable, it can have a different type: `let n = "42";` can be followed
//!   by `let n: i32 = n.parse().unwrap();`.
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
