//! # 11.11: Traits that require other traits
//!
//! **Fix it: this file does not compile yet**
//!
//! `Entity::label` uses `Display` and `id`, but nothing guarantees that `Self` is displayable.
//! Fix the trait declaration, then satisfy the new requirement for `City`.
//!
//! ## Hints
//!
//! 1. `trait A: B` means that anything implementing `A` must also implement `B`.
//!
//! Check: `cargo ex 11 11`   Run `main`: `cargo ex run 11 11`

use std::fmt;

trait Entity {
    fn id(&self) -> u32;

    fn label(&self) -> String {
        format!("#{} {}", self.id(), self)
    }
}

struct City {
    id: u32,
    name: String,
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
