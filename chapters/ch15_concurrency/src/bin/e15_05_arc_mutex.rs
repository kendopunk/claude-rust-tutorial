//! # 15.5: Shared mutable state
//!
//! **Implement: replace each `todo!()`**
//!
//! Count words over several texts in parallel, one thread per text, into one shared map.
//!
//! ## Hints
//!
//! 1. `Arc` shares ownership, and `Mutex` provides exclusive access. Which is on the outside?
//! 2. Lock once per word or once per text? Consider contention.
//!
//! Check: `cargo ex 15 5`   Run `main`: `cargo ex run 15 5`

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn word_counts(texts: Vec<String>) -> HashMap<String, usize> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let texts = (0..8).map(|i| format!("a b a w{i}")).collect();
        let c = word_counts(texts);
        assert_eq!((c["a"], c["b"], c["w3"], c.len()), (16, 8, 1, 10));
    }
}
