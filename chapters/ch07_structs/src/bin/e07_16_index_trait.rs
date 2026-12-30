//! # 7.16: Making a struct indexable
//!
//! **Implement: replace each `todo!()`**
//!
//! Store a grid in one flat `Vec`, row by row, and make `grid[(row, col)]` work for both
//! reading and writing.
//!
//! ## Hints
//!
//! 1. Two traits from `std::ops` are involved, and the mutable one builds on the other.
//! 2. What stops `(0, 5)` from silently landing in the next row of a 3-column grid?
//!
//! Check: `cargo ex 7 16`   Run `main`: `cargo ex run 7 16`

use std::ops::{Index, IndexMut};

struct Grid {
    cols: usize,
    cells: Vec<char>,
}

impl Grid {
    fn new(rows: usize, cols: usize, fill: char) -> Self {
        todo!()
    }
}

impl Index<(usize, usize)> for Grid {
    type Output = char;
    fn index(&self, (row, col): (usize, usize)) -> &char {
        todo!()
    }
}

impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut char {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes() {
        let mut g = Grid::new(2, 3, '.');
        g[(1, 2)] = '#';
        assert_eq!((g[(1, 2)], g[(0, 2)]), ('#', '.'));
        assert_eq!(g.cells.iter().collect::<String>(), ".....#");
    }
    #[test]
    #[should_panic(expected = "out of range")]
    fn bad_column() {
        let _ = Grid::new(2, 3, '.')[(0, 3)];
    }
}
