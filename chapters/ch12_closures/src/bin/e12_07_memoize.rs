//! # 12.7: Caching a function's results
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement `Memo`, which calls the wrapped function at most once per argument.
//!
//! ## Hints
//!
//! 1. Which bounds does a `HashMap` key need? Which does the returned value need if it's also
//!    kept?
//! 2. In `entry(..).or_insert_with(..)`, the key is moved. Who needs it afterwards?
//!
//! Check: `cargo ex 12 7`   Run `main`: `cargo ex run 12 7`

use std::collections::HashMap;
use std::hash::Hash;

struct Memo<A, R, F: Fn(&A) -> R> {
    f: F,
    cache: HashMap<A, R>,
}

impl<A: Eq + Hash, R: Clone, F: Fn(&A) -> R> Memo<A, R, F> {
    fn new(f: F) -> Self {
        todo!()
    }

    fn get(&mut self, arg: A) -> R {
        todo!()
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
