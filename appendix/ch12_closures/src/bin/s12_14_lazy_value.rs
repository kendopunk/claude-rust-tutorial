//! # Answer 12.14: A lazily computed value
//!
//! ## Why
//!
//! Calling an `FnOnce` consumes it, so it must be moved out from behind `&mut self`: hence
//! `Option<F>` plus `take`. `std::cell::LazyCell` and `std::sync::LazyLock` are the finished
//! versions that work through `&self`.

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
        if let Some(init) = self.init.take() {
            self.value = Some(init());
        }
        self.value.as_ref().expect("set when init was taken")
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
