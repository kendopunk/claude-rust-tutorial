//! # 10.9: Eager and lazy fallbacks
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! `fallback` counts how often it's called. Predict the counter after each function runs with
//! `Some(1)`, i.e. when *no* fallback is needed.
//!
//! ## Hints
//!
//! 1. When are a function's arguments evaluated?
//! 2. Is `fallback()` an argument here, or is it inside a closure?
//!
//! Check: `cargo ex 10 9`   Run `main`: `cargo ex run 10 9`

use std::cell::Cell;

thread_local!(static CALLS: Cell<u32> = const { Cell::new(0) });

fn fallback() -> i32 {
    CALLS.set(CALLS.get() + 1);
    0
}

fn a(x: Option<i32>) -> i32 {
    x.unwrap_or(fallback())
}

fn b(x: Option<i32>) -> i32 {
    x.unwrap_or_else(fallback)
}

fn c(x: Option<i32>) -> i32 {
    x.or(Some(fallback())).unwrap()
}

fn d(x: Option<i32>) -> i32 {
    x.map_or_else(fallback, |v| v + 1)
}

/// The number of calls to `fallback` made by a, b, c and d.
const ANSWER: [u32; 4] = [9; 4];

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prediction() {
        let functions: [fn(Option<i32>) -> i32; 4] = [a, b, c, d];
        for (i, f) in functions.iter().enumerate() {
            CALLS.set(0);
            f(Some(1));
            assert!(
                CALLS.get() == ANSWER[i],
                "function {} is wrong",
                ["a", "b", "c", "d"][i]
            );
        }
    }
}
