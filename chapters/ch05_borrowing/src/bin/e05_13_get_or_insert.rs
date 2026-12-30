//! # 5.13: The conditional return problem
//!
//! **Fix it: this file does not compile yet**
//!
//! This logic is sound, but the current borrow checker rejects it. Rewrite it so it hashes the
//! key as few times as you can.
//!
//! ## Hints
//!
//! 1. On the early-return path the borrow must last for the caller's lifetime, and the checker
//!    applies that to every path.
//! 2. The map's entry API is designed for exactly this.
//!
//! Check: `cargo ex 5 13`   Run `main`: `cargo ex run 5 13`

use std::collections::HashMap;

fn square_cached(cache: &mut HashMap<u64, u64>, n: u64) -> &mut u64 {
    match cache.get_mut(&n) {
        Some(v) => return v,
        None => {}
    }
    cache.insert(n, n * n);
    cache.get_mut(&n).unwrap()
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
