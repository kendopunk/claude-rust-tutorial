//! # 13.4: Walking in parallel
//!
//! **Implement: replace each `todo!()`**
//!
//! `hamming` counts the positions at which two strings differ, or gives `None` if their
//! character counts differ. `positions` lists the 0-based indices where `needle` occurs.
//!
//! ## Hints
//!
//! 1. `zip` stops at the shorter side without telling you.
//! 2. `filter_map` can test and transform in one step, and `bool::then_some` helps.
//!
//! Check: `cargo ex 13 4`   Run `main`: `cargo ex run 13 4`

fn hamming(a: &str, b: &str) -> Option<usize> {
    todo!()
}

fn positions(values: &[i32], needle: i32) -> Vec<usize> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances() {
        assert_eq!(hamming("karolin", "kathrin"), Some(3));
        assert_eq!(hamming("é", "e"), Some(1));
        assert_eq!(hamming("ab", "abc"), None);
    }
    #[test]
    fn finds_positions() {
        assert_eq!(positions(&[7, 1, 7], 7), [0, 2]);
    }
}
