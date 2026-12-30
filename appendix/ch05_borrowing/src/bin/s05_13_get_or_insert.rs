//! # Answer 5.13: The conditional return problem
//!
//! ## Why
//!
//! Returning `v` from one arm makes the borrow of `cache` last as long as the function's output
//! lifetime, and today's checker (NLL) extends that to the `None` arm as well. The
//! next-generation checker, Polonius, is meant to accept it. `entry(..).or_insert_with(..)`
//! avoids the issue and does one lookup.

use std::collections::HashMap;

fn square_cached(cache: &mut HashMap<u64, u64>, n: u64) -> &mut u64 {
    cache.entry(n).or_insert_with(|| n * n)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches() {
        let mut cache = HashMap::new();
        assert_eq!(*square_cached(&mut cache, 4), 16);
        *square_cached(&mut cache, 4) = 0;
        assert_eq!(*square_cached(&mut cache, 4), 0);
        assert_eq!(cache.len(), 1);
    }
}
