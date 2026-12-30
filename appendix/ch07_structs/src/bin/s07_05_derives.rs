//! # Answer 7.5: Which derives are missing?
//!
//! ## Why
//!
//! `HashSet` needs `Eq + Hash`, `Eq` needs `PartialEq`, `sort` needs `Ord`, which needs
//! `PartialOrd` and `Eq`, and `assert_eq!` needs `Debug`. Derived `Ord` compares fields from
//! top to bottom, so row comes first here.

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
