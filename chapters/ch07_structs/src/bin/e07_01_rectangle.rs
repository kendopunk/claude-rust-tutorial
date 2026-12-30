//! # 7.1: Constructors and methods
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement the associated functions and methods. `new` rejects zero-sized sides.
//!
//! ## Hints
//!
//! 1. Inside the `impl`, `Self` is an alias for the type.
//! 2. Can `square` reuse `new`? Can `fits_inside` be written once and checked for both
//!    rotations?
//!
//! Check: `cargo ex 7 1`   Run `main`: `cargo ex run 7 1`

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Option<Self> {
        todo!()
    }

    fn square(side: u32) -> Option<Self> {
        todo!()
    }

    /// The same rectangle turned by 90 degrees.
    fn rotated(self) -> Self {
        todo!()
    }

    /// Whether `self` fits inside `other`, possibly after rotating it. Equal sizes fit.
    fn fits_inside(&self, other: &Rectangle) -> bool {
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
    fn constructs() {
        assert_eq!(
            Rectangle::new(2, 3),
            Some(Rectangle {
                width: 2,
                height: 3
            })
        );
        assert_eq!(Rectangle::new(0, 3), None);
        assert_eq!(Rectangle::square(4), Rectangle::new(4, 4));
    }
    #[test]
    fn fits() {
        let [small, tall, big] =
            [(2, 3), (1, 9), (3, 2)].map(|(w, h)| Rectangle::new(w, h).unwrap());
        assert!(small.fits_inside(&big));
        assert!(!tall.fits_inside(&big));
    }
}
