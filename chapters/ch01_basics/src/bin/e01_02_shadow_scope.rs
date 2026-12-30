//! # 1.2: Shadowing and scope
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Work out what `puzzle` returns, then fill in `ANSWER`.
//!
//! ## Hints
//!
//! 1. `let` always creates a new binding; plain `=` changes an existing one.
//! 2. Ask which binding each name refers to at the moment a scope ends.
//!
//! Check: `cargo ex 1 2`   Run `main`: `cargo ex run 1 2`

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
    let r1 = puzzle();
    dbg!(r1);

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
