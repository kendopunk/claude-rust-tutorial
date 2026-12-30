//! # 9.15: A small LRU cache
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a cache with a fixed capacity that evicts the least recently used key. `get` and
//! `put` both count as use. O(capacity) per operation is fine.
//!
//! ## Hints
//!
//! 1. Combine a map for the values with a queue for the order of use.
//! 2. Write one private helper that moves a key to the "most recent" end.
//!
//! Check: `cargo ex 9 15`   Run `main`: `cargo ex run 9 15`

use std::collections::{HashMap, VecDeque};

struct Lru {
    capacity: usize,
    values: HashMap<String, i32>,
    order: VecDeque<String>, // front = least recently used
}

impl Lru {
    /// Assume `capacity > 0`.
    fn new(capacity: usize) -> Self {
        Self {
            capacity,
            values: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn get(&mut self, key: &str) -> Option<i32> {
        todo!()
    }

    fn put(&mut self, key: &str, value: i32) {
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
    fn evicts_least_recent() {
        let mut c = Lru::new(2);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.get("a"), Some(1));
        c.put("c", 3);
        assert_eq!(c.get("b"), None);
        assert_eq!((c.get("a"), c.get("c")), (Some(1), Some(3)));
    }
    #[test]
    fn overwriting_does_not_evict() {
        let mut c = Lru::new(2);
        c.put("a", 1);
        c.put("b", 2);
        c.put("a", 10);
        c.put("c", 3);
        assert_eq!(
            (c.get("a"), c.get("b"), c.get("c")),
            (Some(10), None, Some(3))
        );
    }
}
