//! # 7.13: Associated constants
//!
//! **Implement: replace each `todo!()`**
//!
//! Temperatures below absolute zero (-273.15 C) can't exist. Implement `new`, which clamps to
//! that limit, and `is_boiling`, using associated constants instead of magic numbers.
//!
//! ## Hints
//!
//! 1. Declare them inside the `impl` with `const NAME: Type = ...;` and refer to them through
//!    `Self::`.
//! 2. A `const` may itself be of type `Self`.
//!
//! Check: `cargo ex 7 13`   Run `main`: `cargo ex run 7 13`

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Celsius(f64);

impl Celsius {
    // Declare `ABSOLUTE_ZERO` and `BOILING` (100 C) here, both of type `Celsius`.
    const ABSOLUTE_ZERO: Celsius = Celsius(0.0);
    const BOILING: Celsius = Celsius(0.0);

    fn new(degrees: f64) -> Self {
        todo!()
    }

    fn is_boiling(self) -> bool {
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
    fn clamps() {
        assert_eq!(Celsius::new(-300.0), Celsius::ABSOLUTE_ZERO);
        assert_eq!(Celsius::new(-300.0).0, -273.15);
        assert_eq!(Celsius::new(20.0).0, 20.0);
    }
    #[test]
    fn boils() {
        assert!(Celsius::new(100.0).is_boiling());
        assert!(!Celsius::new(99.9).is_boiling());
    }
}
