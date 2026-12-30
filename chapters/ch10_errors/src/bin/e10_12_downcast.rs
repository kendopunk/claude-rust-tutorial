//! # 10.12: Recovering the concrete error
//!
//! **Implement: replace each `todo!()`**
//!
//! `classify` decides whether an operation may be retried. I/O errors of kind `TimedOut` or
//! `Interrupted` give `"retry"`, other I/O errors `"io"`, a `ParseIntError` `"bad input"`, and
//! everything else `"unknown"`.
//!
//! ## Hints
//!
//! 1. `dyn Error` has the methods `is` and `downcast_ref`.
//! 2. `io::Error` has a `kind()`.
//!
//! Check: `cargo ex 10 12`   Run `main`: `cargo ex run 10 12`

use std::{error::Error, io, num::ParseIntError};

fn classify(error: &(dyn Error + 'static)) -> &'static str {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies() {
        assert_eq!(classify(&io::Error::from(io::ErrorKind::TimedOut)), "retry");
        assert_eq!(classify(&io::Error::from(io::ErrorKind::NotFound)), "io");
        assert_eq!(classify(&"x".parse::<i32>().unwrap_err()), "bad input");
        assert_eq!(classify(&"x".parse::<f32>().unwrap_err()), "unknown");
    }
}
