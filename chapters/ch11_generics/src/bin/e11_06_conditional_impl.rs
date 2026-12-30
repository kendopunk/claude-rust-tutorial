//! # 11.6: Methods that exist only sometimes
//!
//! **Implement: replace each `todo!()`**
//!
//! `Pair<T>` works for any `T`. Provide `swapped` for all types, `larger` only for comparable
//! ones, and implement `Display` as `"(a, b)"` only when `T` is displayable.
//!
//! ## Hints
//!
//! 1. You may write several `impl` blocks with different bounds.
//! 2. Put bounds on impls rather than on the struct definition.
//!
//! Check: `cargo ex 11 6`   Run `main`: `cargo ex run 11 6`

use std::fmt;

#[derive(Debug, PartialEq)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn swapped(self) -> Pair<T> {
        todo!()
    }
}

impl<T: PartialOrd> Pair<T> {
    /// The larger one; `a` if neither is.
    fn larger(&self) -> &T {
        todo!()
    }
}

impl<T: fmt::Display> fmt::Display for Pair<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Opaque;
    #[test]
    fn works_for_anything() {
        let _ = Pair {
            a: Opaque,
            b: Opaque,
        }
        .swapped();
        assert_eq!(Pair { a: 1, b: 2 }.swapped(), Pair { a: 2, b: 1 });
    }
    #[test]
    fn conditional_methods() {
        assert_eq!(Pair { a: "x", b: "y" }.larger(), &"y");
        assert_eq!(Pair { a: 1.5, b: 2.0 }.to_string(), "(1.5, 2)");
    }
}
