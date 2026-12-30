//! # 12.1: Calling a closure that mutates
//!
//! **Fix it: this file does not compile yet**
//!
//! Two things are missing: one in `count_calls`, one in the signature of `repeat`.
//!
//! ## Hints
//!
//! 1. Calling an `FnMut` closure needs mutable access to the closure itself.
//! 2. What trait does a closure have if it changes a captured variable?
//!
//! Check: `cargo ex 12 1`   Run `main`: `cargo ex run 12 1`

fn repeat(n: usize, f: impl Fn()) {
    for _ in 0..n {
        f();
    }
}

fn count_calls() -> i32 {
    let mut count = 0;
    let bump = || count += 1;
    bump();
    repeat(4, bump);
    count
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(count_calls(), 5);
    }
}
