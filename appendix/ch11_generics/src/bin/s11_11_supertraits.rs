//! # Answer 11.11: Traits that require other traits
//!
//! ## Why
//!
//! A supertrait bound lets default methods use the supertrait, and lets generic code with `T:
//! Entity` use `Display` too. It isn't inheritance: `City` still implements the two traits
//! separately.

use std::fmt;

trait Entity: fmt::Display {
    fn id(&self) -> u32;

    fn label(&self) -> String {
        format!("#{} {}", self.id(), self)
    }
}

struct City {
    id: u32,
    name: String,
}

impl fmt::Display for City {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl Entity for City {
    fn id(&self) -> u32 {
        self.id
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(
            City {
                id: 3,
                name: "Oslo".into()
            }
            .label(),
            "#3 Oslo"
        );
    }
}
