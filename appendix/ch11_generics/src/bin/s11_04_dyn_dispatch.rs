//! # Answer 11.4: A list of different types
//!
//! ## Why
//!
//! `Box<dyn Area>` is a fat pointer (data + vtable) with uniform size, and methods are looked
//! up at run time. Generics are monomorphized instead: faster calls and inlining, but one
//! concrete type per instantiation. With a closed set of shapes, an enum is a third option.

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

fn shapes() -> Vec<Box<dyn Area>> {
    vec![Box::new(Square(2.0)), Box::new(Rect(1.0, 3.0))]
}

fn total(shapes: &[Box<dyn Area>]) -> f64 {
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
