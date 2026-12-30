//! # 11.8: Blanket implementations
//!
//! **Fix it: this file does not compile yet**
//!
//! Give *every* `Display` type a `shout()` method that returns its text in uppercase with a
//! `"!"` at the end.
//!
//! ## Hints
//!
//! 1. `impl<T: Bound> Trait for T`
//! 2. Should `str`, which is unsized, be covered? `?Sized` relaxes the default bound.
//!
//! Check: `cargo ex 11 8`   Run `main`: `cargo ex run 11 8`

use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

// Write one impl that covers every `Display` type.
impl Shout for () {
    fn shout(&self) -> String {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts() {
        assert_eq!("hey".shout(), "HEY!");
        assert_eq!(42.shout(), "42!");
        assert_eq!(true.shout(), "TRUE!");
        let d: &dyn Display = &'x';
        assert_eq!(d.shout(), "X!");
    }
}
