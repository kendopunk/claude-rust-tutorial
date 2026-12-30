//! # 3.6: Globals that need run-time setup
//!
//! **Fix it: this file does not compile yet**
//!
//! A `static` initializer must be a constant expression, and building a `HashMap` isn't one.
//! Make the table initialize itself on first use, using only `std`.
//!
//! ## Hints
//!
//! 1. Look in `std::sync` for a type whose name starts with `Lazy`.
//! 2. It takes a closure, and derefs to the value inside.
//!
//! Check: `cargo ex 3 6`   Run `main`: `cargo ex run 3 6`

use std::collections::HashMap;
use std::sync::LazyLock;

static CODES: HashMap<&'static str, u16> =
    HashMap::from([("ok", 200), ("not found", 404), ("teapot", 418)]);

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
