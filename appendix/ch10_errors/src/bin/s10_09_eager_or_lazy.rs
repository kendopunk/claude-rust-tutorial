//! # Answer 10.9: Eager and lazy fallbacks
//!
//! ## Why
//!
//! `unwrap_or(fallback())` evaluates its argument before the call, whether it's needed or not:
//! 1. The same goes for `or(..)`: 1. `unwrap_or_else(fallback)` and `map_or_else` pass the
//! function itself and only call it for `None`: 0. Clippy: `or_fun_call`.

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
const ANSWER: [u32; 4] = [1, 0, 1, 0];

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
