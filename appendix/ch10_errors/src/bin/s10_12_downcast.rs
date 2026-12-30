//! # Answer 10.12: Recovering the concrete error
//!
//! ## Why
//!
//! `downcast_ref::<T>()` compares type ids and returns `Option<&T>`. It's a run-time check, so
//! use it at the edges of a program and prefer enums where the set of errors is known.

use std::{error::Error, io, num::ParseIntError};

fn classify(error: &(dyn Error + 'static)) -> &'static str {
    if let Some(e) = error.downcast_ref::<io::Error>() {
        match e.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::Interrupted => "retry",
            _ => "io",
        }
    } else if error.is::<ParseIntError>() {
        "bad input"
    } else {
        "unknown"
    }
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
