//! # 12.14: A lazily computed value
//!
//! **Implement: replace each `todo!()`**
//!
//! `Lazy::get` runs the closure the first time only, and returns a reference to the stored
//! value. The closure is `FnOnce`, so you have to get it out of the struct to call it.
//!
//! ## Hints
//!
//! 1. An enum or two `Option`s can represent "not computed yet" versus "done".
//! 2. `Option::take` gives you ownership of the closure.
//!
//! Check: `cargo ex 12 14`   Run `main`: `cargo ex run 12 14`

struct Lazy<T, F: FnOnce() -> T> {
    init: Option<F>,
    value: Option<T>,
}

impl<T, F: FnOnce() -> T> Lazy<T, F> {
    fn new(init: F) -> Self {
        Lazy {
            init: Some(init),
            value: None,
        }
    }

    fn get(&mut self) -> &T {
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
    fn runs_once() {
        let runs = Cell::new(0);
        let text = String::from("hello");
        let mut lazy = Lazy::new(|| {
            runs.set(runs.get() + 1);
            text
        });
        assert_eq!(runs.get(), 0);
        assert_eq!(lazy.get(), "hello");
        assert_eq!(lazy.get(), "hello");
        assert_eq!(runs.get(), 1);
    }
}
