//! # 7.15: Encapsulation and modules
//!
//! **Fix it: this file does not compile yet**
//!
//! Privacy in Rust is per *module*, not per type. Fix the errors outside `mod thermostat`
//! without making the field public. You may add one small method to the module.
//!
//! ## Hints
//!
//! 1. What invariant would a public `target` field let callers break?
//! 2. Reading needs an accessor. Writing should go through the method that already exists.
//!
//! Check: `cargo ex 7 15`   Run `main`: `cargo ex run 7 15`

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
    }
}

use thermostat::Thermostat;

fn party_mode() -> i32 {
    let mut t = Thermostat { target: 20 };
    t.target = 99;
    t.target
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
