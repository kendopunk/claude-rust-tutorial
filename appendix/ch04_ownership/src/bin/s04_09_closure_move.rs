//! # Answer 4.9: Returning a closure that owns its data
//!
//! ## Why
//!
//! `move` forces capture by value, so the closure owns `prefix`. Without it the closure would
//! hold a reference into a dead stack frame. It's still callable many times (`Fn`), as the body
//! only *reads* the captured string.

fn make_logger(name: &str) -> impl Fn(&str) -> String {
    let prefix = format!("[{name}] ");
    move |message| format!("{prefix}{message}")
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
