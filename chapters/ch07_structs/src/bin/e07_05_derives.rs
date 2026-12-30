//! # 7.5: Which derives are missing?
//!
//! **Fix it: this file does not compile yet**
//!
//! Add the necessary derives, and only those. The tests put `Tile`s in a `HashSet`, sort them
//! and print them on failure.
//!
//! ## Hints
//!
//! 1. Each error message names a missing trait. Some traits require others as supertraits.
//! 2. Derived ordering compares fields in a particular order. Which one do the tests expect?
//!
//! Check: `cargo ex 7 5`   Run `main`: `cargo ex run 7 5`

struct Tile {
    row: u8,
    col: u8,
}

fn unique_sorted(tiles: Vec<Tile>) -> Vec<Tile> {
    let set: std::collections::HashSet<Tile> = tiles.into_iter().collect();
    let mut out: Vec<Tile> = set.into_iter().collect();
    out.sort();
    out
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedups_and_sorts() {
        let t = |row, col| Tile { row, col };
        assert_eq!(
            unique_sorted(vec![t(2, 0), t(1, 9), t(2, 0), t(1, 3)]),
            vec![t(1, 3), t(1, 9), t(2, 0)]
        );
    }
}
