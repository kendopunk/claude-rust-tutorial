//! # Answer 7.13: Associated constants
//!
//! ## Why
//!
//! Associated constants keep the numbers namespaced under the type, as with `u8::MAX`. A
//! constant of type `Self`, such as `Celsius::ABSOLUTE_ZERO`, is a common alternative to a
//! zero-argument constructor.

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Celsius(f64);

impl Celsius {
    const ABSOLUTE_ZERO: Celsius = Celsius(-273.15);
    const BOILING: Celsius = Celsius(100.0);

    fn new(degrees: f64) -> Self {
        Celsius(degrees.max(Self::ABSOLUTE_ZERO.0))
    }

    fn is_boiling(self) -> bool {
        self >= Self::BOILING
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
