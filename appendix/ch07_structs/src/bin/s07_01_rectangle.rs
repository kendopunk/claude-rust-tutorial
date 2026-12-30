//! # Answer 7.1: Constructors and methods
//!
//! ## Why
//!
//! Associated functions have no `self`; `new` is only a convention. Delegating `square` to
//! `new` keeps the validation in one place. Field init shorthand (`Self { width, height }`)
//! avoids repetition.

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self { width, height })
    }

    fn square(side: u32) -> Option<Self> {
        Self::new(side, side)
    }

    /// The same rectangle turned by 90 degrees.
    fn rotated(self) -> Self {
        Self {
            width: self.height,
            height: self.width,
        }
    }

    /// Whether `self` fits inside `other`, possibly after rotating it. Equal sizes fit.
    fn fits_inside(&self, other: &Rectangle) -> bool {
        let fits = |r: Rectangle| r.width <= other.width && r.height <= other.height;
        fits(*self) || fits(self.rotated())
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
