//! # Answer 11.8: Blanket implementations
//!
//! ## Why
//!
//! `T: Display + ?Sized` covers `str` and `dyn Display` as well. The standard library's
//! `impl<T: Display + ?Sized> ToString for T` is the same pattern. The cost: no one can add an
//! overlapping impl.

use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display + ?Sized> Shout for T {
    fn shout(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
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
