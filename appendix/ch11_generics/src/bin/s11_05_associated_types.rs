//! # Answer 11.5: Associated types
//!
//! ## Why
//!
//! With an associated type there is exactly one choice per implementor, so callers never need
//! to spell it out. A generic parameter (`Storage<K>`) would allow several impls per type. A
//! `where` clause can put bounds on associated types.

trait Storage {
    type Key;
    type Value;
    fn load(&self, key: &Self::Key) -> Option<&Self::Value>;
    fn store(&mut self, key: Self::Key, value: Self::Value);
}

#[derive(Default)]
struct Slots(Vec<Option<String>>);

impl Storage for Slots {
    type Key = usize;
    type Value = String;

    fn load(&self, key: &usize) -> Option<&String> {
        self.0.get(*key)?.as_ref()
    }

    /// Grows as needed.
    fn store(&mut self, key: usize, value: String) {
        if key >= self.0.len() {
            self.0.resize(key + 1, None);
        }
        self.0[key] = Some(value);
    }
}

fn copy_value<S: Storage>(storage: &mut S, from: &S::Key, to: S::Key) -> bool
where
    S::Value: Clone,
{
    match storage.load(from).cloned() {
        Some(value) => {
            storage.store(to, value);
            true
        }
        None => false,
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores() {
        let mut s = Slots::default();
        s.store(2, "x".into());
        assert_eq!(s.load(&2), Some(&"x".to_string()));
        assert_eq!((s.load(&0), s.load(&9)), (None, None));
    }
    #[test]
    fn copies() {
        let mut s = Slots::default();
        s.store(0, "x".into());
        assert!(copy_value(&mut s, &0, 5));
        assert_eq!(s.load(&5), Some(&"x".to_string()));
        assert!(!copy_value(&mut s, &1, 0));
    }
}
