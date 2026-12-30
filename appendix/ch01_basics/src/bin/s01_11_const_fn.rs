//! # Answer 1.11: Functions that run at compile time
//!
//! ## Why
//!
//! `const fn` may be called in const contexts such as array lengths, and still works at run
//! time. The body may use only const-compatible operations. Integer arithmetic, `if` and
//! `while` are fine. A `for` loop isn't, because it goes through the `Iterator` trait.

const fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

const CELLS: usize = gcd(48, 36);
static GRID: [u8; CELLS] = [0; CELLS];

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_is_sized() {
        assert_eq!(GRID.len(), 12);
    }
    #[test]
    fn still_works_at_runtime() {
        assert_eq!(gcd(17, 5), 1);
    }
}
