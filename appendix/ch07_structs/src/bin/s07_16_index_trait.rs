//! # Answer 7.16: Making a struct indexable
//!
//! ## Why
//!
//! `IndexMut: Index`, so `Output` is defined only once. A flat vector is one allocation and
//! cache-friendly. The assertion matters: without it an out-of-range column would alias the
//! next row.

use std::ops::{Index, IndexMut};

struct Grid {
    cols: usize,
    cells: Vec<char>,
}

impl Grid {
    fn new(rows: usize, cols: usize, fill: char) -> Self {
        Grid {
            cols,
            cells: vec![fill; rows * cols],
        }
    }
}

impl Index<(usize, usize)> for Grid {
    type Output = char;
    fn index(&self, (row, col): (usize, usize)) -> &char {
        assert!(col < self.cols, "column {col} out of range");
        &self.cells[row * self.cols + col]
    }
}

impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut char {
        assert!(col < self.cols, "column {col} out of range");
        &mut self.cells[row * self.cols + col]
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
