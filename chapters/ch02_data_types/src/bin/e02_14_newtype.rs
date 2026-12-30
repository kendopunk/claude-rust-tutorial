//! # 2.14: Units as types
//!
//! **Implement: replace each `todo!()`**
//!
//! Make mixing up units impossible. Implement the conversion from `Feet` to `Meters` (1 ft =
//! 0.3048 m), then use it in `total`, which adds a length in each unit.
//!
//! ## Hints
//!
//! 1. Implementing `From` gives you `Into` for free.
//! 2. The field of a tuple struct is reached with `.0`.
//!
//! Check: `cargo ex 2 14`   Run `main`: `cargo ex run 2 14`

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(feet: Feet) -> Self {
        todo!()
    }
}

fn total(a: Meters, b: Feet) -> Meters {
    todo!()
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
