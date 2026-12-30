//! # Answer 7.15: Encapsulation and modules
//!
//! ## Why
//!
//! Outside the module, a struct with a private field can be neither built with a literal nor
//! accessed directly. All changes must go through methods that maintain the 5..=30 invariant.

mod thermostat {
    pub struct Thermostat {
        target: i32,
    }

    impl Thermostat {
        pub fn new() -> Self {
            Thermostat { target: 20 }
        }

        /// Sets the target, limited to 5..=30.
        pub fn set_target(&mut self, degrees: i32) {
            self.target = degrees.clamp(5, 30);
        }

        pub fn target(&self) -> i32 {
            self.target
        }
    }
}

use thermostat::Thermostat;

fn party_mode() -> i32 {
    let mut t = Thermostat::new();
    t.set_target(99);
    t.target()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invariant_holds() {
        assert_eq!(party_mode(), 30);
    }
}
