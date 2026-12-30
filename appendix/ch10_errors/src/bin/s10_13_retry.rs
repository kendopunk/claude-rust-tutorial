//! # Answer 10.13: Retrying a fallible operation
//!
//! ## Why
//!
//! The arm order encodes the policy: success returns, `Transient` with attempts left continues,
//! and everything else returns the error. `FnMut` is the least restrictive bound for something
//! called repeatedly.

#[derive(Debug, PartialEq)]
enum OpError {
    Transient(u32),
    Fatal,
}

fn retry<T>(max: u32, mut operation: impl FnMut(u32) -> Result<T, OpError>) -> Result<T, OpError> {
    let mut attempt = 1;
    loop {
        match operation(attempt) {
            Err(OpError::Transient(_)) if attempt < max => attempt += 1,
            result => return result,
        }
    }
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
