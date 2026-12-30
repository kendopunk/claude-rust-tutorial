//! # Answer 1.15: Functions that never return
//!
//! ## Why
//!
//! With no return type, `fail` claims to return `()`, which isn't a `u16`. `-> !` (the never
//! type) promises it doesn't return, and `!` coerces to any type. `panic!`, `return`, `break`
//! and `std::process::exit` rely on the same rule.

fn fail(reason: &str) -> ! {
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
