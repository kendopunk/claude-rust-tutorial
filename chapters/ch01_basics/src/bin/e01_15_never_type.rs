//! # 1.15: Functions that never return
//!
//! **Fix it: this file does not compile yet**
//!
//! `fail` always panics, yet the compiler says the `match` arms disagree. Correct `fail`'s
//! signature. Don't touch `port_or_die`.
//!
//! ## Hints
//!
//! 1. What does a function return if its signature names no return type?
//! 2. Rust has a special type for "control never comes back", and it coerces to anything.
//!
//! Check: `cargo ex 1 15`   Run `main`: `cargo ex run 1 15`

fn fail(reason: &str) {
    panic!("fatal: {reason}")
}

fn port_or_die(s: &str) -> u16 {
    match s.parse() {
        Ok(port) => port,
        Err(_) => fail("bad port"),
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_port() {
        assert_eq!(port_or_die("8080"), 8080);
    }
    #[test]
    #[should_panic(expected = "fatal: bad port")]
    fn bad_port() {
        port_or_die("http");
    }
}
