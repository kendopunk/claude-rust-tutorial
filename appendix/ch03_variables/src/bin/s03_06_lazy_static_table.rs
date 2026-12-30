//! # Answer 3.6: Globals that need run-time setup
//!
//! ## Why
//!
//! `LazyLock::new(|| ...)` is itself const; the closure runs once on first access, with other
//! threads waiting. It implements `Deref`, so `CODES.get(..)` still works. Use `OnceLock`
//! instead when the value comes from outside, for example from command-line arguments.

use std::collections::HashMap;
use std::sync::LazyLock;

static CODES: LazyLock<HashMap<&'static str, u16>> =
    LazyLock::new(|| HashMap::from([("ok", 200), ("not found", 404), ("teapot", 418)]));

fn code(name: &str) -> Option<u16> {
    CODES.get(name).copied()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up() {
        assert_eq!(code("teapot"), Some(418));
        assert_eq!(code("nope"), None);
    }
}
