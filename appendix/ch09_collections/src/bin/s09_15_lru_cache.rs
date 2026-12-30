//! # Answer 9.15: A small LRU cache
//!
//! ## Why
//!
//! The map answers "what", the deque answers "how recent". `touch` centralizes the order
//! bookkeeping. A production LRU uses an index-linked list to make `touch` O(1); see the `lru`
//! crate.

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
        let value = *self.values.get(key)?;
        self.touch(key);
        Some(value)
    }

    fn put(&mut self, key: &str, value: i32) {
        if !self.values.contains_key(key)
            && self.values.len() == self.capacity
            && let Some(oldest) = self.order.pop_front()
        {
            self.values.remove(&oldest);
        }
        self.values.insert(key.to_string(), value);
        self.touch(key);
    }

    fn touch(&mut self, key: &str) {
        self.order.retain(|k| k != key);
        self.order.push_back(key.to_string());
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
