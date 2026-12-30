//! # 4.9: Returning a closure that owns its data
//!
//! **Fix it: this file does not compile yet**
//!
//! The closure outlives the function that made it, but its captures don't. Fix it.
//!
//! ## Hints
//!
//! 1. By default a closure captures in the least demanding way that works. Here, that's by
//!    reference.
//! 2. One keyword changes the capture mode.
//!
//! Check: `cargo ex 4 9`   Run `main`: `cargo ex run 4 9`

fn make_logger(name: &str) -> impl Fn(&str) -> String {
    let prefix = format!("[{name}] ");
    |message| format!("{prefix}{message}")
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs() {
        let log = make_logger("db");
        assert_eq!(log("up"), "[db] up");
        assert_eq!(log("down"), "[db] down");
    }
}
