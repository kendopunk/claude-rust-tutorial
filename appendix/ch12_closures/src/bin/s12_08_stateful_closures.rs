//! # Answer 12.8: Closures with private state
//!
//! ## Why
//!
//! A `move` closure over a `mut` local is a tiny object with a private field. Each call to the
//! factory makes independent state.

fn counter(start: i32, step: i32) -> impl FnMut() -> i32 {
    let mut next = start;
    move || {
        let current = next;
        next += step;
        current
    }
}

/// Assume `n > 0`.
fn debounce(n: u32) -> impl FnMut() -> bool {
    let mut calls = 0;
    move || {
        calls = (calls + 1) % n;
        calls == 0
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let (mut a, mut b) = (counter(0, 5), counter(10, -1));
        assert_eq!([a(), a(), b(), a(), b()], [0, 5, 10, 10, 9]);
    }
    #[test]
    fn debounces() {
        let mut d = debounce(3);
        assert_eq!(
            [d(), d(), d(), d(), d(), d()],
            [false, false, true, false, false, true]
        );
    }
}
