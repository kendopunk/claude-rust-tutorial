//! # Answer 11.6: Methods that exist only sometimes
//!
//! ## Why
//!
//! Conditional impls keep the type maximally usable: `Pair<Vec<u8>>` is fine, it just has no
//! `larger`. This is how `Vec<T>: Clone` holds only when `T: Clone`.

use std::fmt;

#[derive(Debug, PartialEq)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn swapped(self) -> Pair<T> {
        Pair {
            a: self.b,
            b: self.a,
        }
    }
}

impl<T: PartialOrd> Pair<T> {
    /// The larger one; `a` if neither is.
    fn larger(&self) -> &T {
        if self.b > self.a { &self.b } else { &self.a }
    }
}

impl<T: fmt::Display> fmt::Display for Pair<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.a, self.b)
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
