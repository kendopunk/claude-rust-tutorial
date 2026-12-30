//! # Answer 2.14: Units as types
//!
//! ## Why
//!
//! A newtype costs nothing at run time but gives the compiler a distinct type to check.
//! Implement `From`, not `Into`: the blanket impl supplies the other direction.

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(feet: Feet) -> Self {
        Meters(feet.0 * 0.3048)
    }
}

fn total(a: Meters, b: Feet) -> Meters {
    let b: Meters = b.into();
    Meters(a.0 + b.0)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts() {
        assert!((Meters::from(Feet(10.0)).0 - 3.048).abs() < 1e-9);
    }
    #[test]
    fn totals() {
        assert!((total(Meters(1.0), Feet(10.0)).0 - 4.048).abs() < 1e-9);
    }
}
