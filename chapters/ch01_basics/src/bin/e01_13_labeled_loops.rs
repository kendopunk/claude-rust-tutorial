//! # 1.13: Labeled loops
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the prime numbers in `2..=max` using two nested loops and a loop label. When a
//! divisor is found, move straight on to the next candidate, with no boolean flag.
//!
//! ## Hints
//!
//! 1. Labels look like lifetimes: `'outer: for ...`.
//! 2. `continue` can name the loop it applies to.
//!
//! Check: `cargo ex 1 13`   Run `main`: `cargo ex run 1 13`

fn primes(max: u32) -> Vec<u32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_primes() {
        assert_eq!(primes(20), [2, 3, 5, 7, 11, 13, 17, 19]);
        assert_eq!(primes(2), [2]);
        assert!(primes(1).is_empty());
    }
}
