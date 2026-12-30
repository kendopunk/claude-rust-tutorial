//! # 11.5: Associated types
//!
//! **Implement: replace each `todo!()`**
//!
//! `Storage` lets each implementor choose its key and value types. Implement it for `Slots`
//! (keys are indices) and write the generic `copy_value`, which copies a value from one key to
//! another and reports whether the source existed.
//!
//! ## Hints
//!
//! 1. Inside a generic function, the types are called `S::Key` and `S::Value`.
//! 2. What must `S::Value` be able to do for `copy_value` to work?
//!
//! Check: `cargo ex 11 5`   Run `main`: `cargo ex run 11 5`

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
        todo!()
    }

    /// Grows as needed.
    fn store(&mut self, key: usize, value: String) {
        todo!()
    }
}

fn copy_value<S: Storage>(storage: &mut S, from: &S::Key, to: S::Key) -> bool
where
    S::Value: Clone,
{
    todo!()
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
