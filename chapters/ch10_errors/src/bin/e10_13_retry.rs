//! # 10.13: Retrying a fallible operation
//!
//! **Implement: replace each `todo!()`**
//!
//! Call `operation` with the attempt number (from 1) until it succeeds or `max` attempts have
//! been made. Return the *last* error if every attempt failed. `Fatal` errors must not be
//! retried. Assume `max >= 1`.
//!
//! ## Hints
//!
//! 1. Loop over the attempts and decide per result: return, or carry on.
//! 2. Which bound allows a closure that changes captured state?
//!
//! Check: `cargo ex 10 13`   Run `main`: `cargo ex run 10 13`

#[derive(Debug, PartialEq)]
enum OpError {
    Transient(u32),
    Fatal,
}

fn retry<T>(max: u32, mut operation: impl FnMut(u32) -> Result<T, OpError>) -> Result<T, OpError> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eventually_succeeds() {
        let r = retry(5, |n| {
            if n < 3 {
                Err(OpError::Transient(n))
            } else {
                Ok(n * 10)
            }
        });
        assert_eq!(r, Ok(30));
    }
    #[test]
    fn gives_up() {
        let mut calls = 0;
        let r: Result<(), _> = retry(3, |n| {
            calls += 1;
            Err(OpError::Transient(n))
        });
        assert_eq!((r, calls), (Err(OpError::Transient(3)), 3));
    }
    #[test]
    fn fatal_stops_at_once() {
        let mut calls = 0;
        let r: Result<(), _> = retry(3, |_| {
            calls += 1;
            Err(OpError::Fatal)
        });
        assert_eq!((r, calls), (Err(OpError::Fatal), 1));
    }
}
