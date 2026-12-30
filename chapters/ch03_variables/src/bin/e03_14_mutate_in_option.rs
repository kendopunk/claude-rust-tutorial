//! # 3.14: Mutating inside an Option
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `level_up` is meant to increase the player's level in place. It compiles, but the change
//! gets lost. Fix it without assigning a new `Option` to the field.
//!
//! ## Hints
//!
//! 1. `u32` is `Copy`. What exactly does `level` hold in this pattern?
//! 2. Match on something other than the field itself.
//!
//! Check: `cargo ex 3 14`   Run `main`: `cargo ex run 3 14`

struct Player {
    level: Option<u32>,
}

impl Player {
    fn level_up(&mut self) {
        if let Some(mut level) = self.level {
            level += 1;
        }
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        let mut p = Player { level: Some(1) };
        p.level_up();
        p.level_up();
        assert_eq!(p.level, Some(3));
    }
    #[test]
    fn no_level_stays_none() {
        let mut p = Player { level: None };
        p.level_up();
        assert_eq!(p.level, None);
    }
}
