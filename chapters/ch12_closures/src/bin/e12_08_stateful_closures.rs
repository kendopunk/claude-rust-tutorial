//! # 12.8: Closures with private state
//!
//! **Implement: replace each `todo!()`**
//!
//! `counter(start, step)` returns a closure that yields successive values. `debounce(n)`
//! returns a closure that gives `true` only on every n-th call.
//!
//! ## Hints
//!
//! 1. Which trait describes closures that modify their own captures?
//! 2. With `move`, a captured `mut` variable becomes the closure's own state.
//!
//! Check: `cargo ex 12 8`   Run `main`: `cargo ex run 12 8`

fn counter(start: i32, step: i32) -> impl FnMut() -> i32 {
    move || todo!()
}

/// Assume `n > 0`.
fn debounce(n: u32) -> impl FnMut() -> bool {
    move || todo!()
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
