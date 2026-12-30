//! # 1.11: Functions that run at compile time
//!
//! **Fix it: this file does not compile yet**
//!
//! `GRID` needs a length known at compile time. Make `gcd` usable there, and keep it one
//! function.
//!
//! ## Hints
//!
//! 1. The compiler's note about "calls in constants" tells you what kind of function is needed.
//! 2. Once that is fixed, check whether everything in the body is allowed at compile time.
//!
//! Check: `cargo ex 1 11`   Run `main`: `cargo ex run 1 11`

fn gcd(mut a: usize, mut b: usize) -> usize {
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
