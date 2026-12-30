//! # Answer 12.7: Caching a function's results
//!
//! ## Why
//!
//! Storing `F` as a type parameter avoids boxing. `self.f` and `self.cache` are separate
//! fields, so calling one while the other is borrowed is allowed.

use std::collections::HashMap;
use std::hash::Hash;

struct Memo<A, R, F: Fn(&A) -> R> {
    f: F,
    cache: HashMap<A, R>,
}

impl<A: Eq + Hash, R: Clone, F: Fn(&A) -> R> Memo<A, R, F> {
    fn new(f: F) -> Self {
        Memo {
            f,
            cache: HashMap::new(),
        }
    }

    fn get(&mut self, arg: A) -> R {
        if let Some(hit) = self.cache.get(&arg) {
            return hit.clone();
        }
        let result = (self.f)(&arg);
        self.cache.insert(arg, result.clone());
        result
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::Cell;
    #[test]
    fn caches() {
        let calls = Cell::new(0);
        let mut m = Memo::new(|s: &String| {
            calls.set(calls.get() + 1);
            s.len()
        });
        assert_eq!(m.get("abc".into()), 3);
        assert_eq!(m.get("abc".into()), 3);
        assert_eq!(calls.get(), 1);
        assert_eq!(m.get("ab".into()), 2);
        assert_eq!(calls.get(), 2);
    }
}
