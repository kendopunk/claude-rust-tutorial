//! # Answer 3.14: Mutating inside an Option
//!
//! ## Why
//!
//! Matching `self.level` by value copies the `u32` out, and the copy is incremented. Matching
//! on `&mut self.level` makes `level` a `&mut u32` into the option. `if let Some(ref mut
//! level)` is the older spelling, and `self.level.as_mut()` works as well.

struct Player {
    level: Option<u32>,
}

impl Player {
    fn level_up(&mut self) {
        if let Some(level) = &mut self.level {
            *level += 1;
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
