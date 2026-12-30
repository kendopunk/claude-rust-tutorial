//! # 11.4: A list of different types
//!
//! **Fix it: this file does not compile yet**
//!
//! `Vec<impl Area>` doesn't exist. Change `total` and `shapes` so one vector can hold both
//! kinds of shape.
//!
//! ## Hints
//!
//! 1. All elements of a vector have the same size. What has a known size and can point to *any*
//!    shape?
//!
//! Check: `cargo ex 11 4`   Run `main`: `cargo ex run 11 4`

trait Area {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Rect(f64, f64);

impl Area for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Area for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
}

fn shapes() -> Vec<impl Area> {
    vec![Square(2.0), Rect(1.0, 3.0)]
}

fn total(shapes: &[impl Area]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals() {
        assert_eq!(shapes().len(), 2);
        assert_eq!(total(&shapes()), 7.0);
    }
}
