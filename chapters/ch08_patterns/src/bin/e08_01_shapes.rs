//! # 8.1: Enums with data
//!
//! **Implement: replace each `todo!()`**
//!
//! Compute the area and scale each shape by a factor.
//!
//! ## Hints
//!
//! 1. Each variant can hold different data, and each arm binds just what it needs.
//! 2. `..` ignores fields you don't care about.
//!
//! Check: `cargo ex 8 1`   Run `main`: `cargo ex run 8 1`

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Circle { radius: f64 },
    Rect { w: f64, h: f64 },
    Point,
}

impl Shape {
    fn area(&self) -> f64 {
        todo!()
    }

    fn scaled(self, k: f64) -> Shape {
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
    fn areas() {
        assert!((Shape::Circle { radius: 2.0 }.area() - 12.566370614).abs() < 1e-6);
        assert_eq!(Shape::Rect { w: 2.0, h: 3.0 }.area(), 6.0);
        assert_eq!(Shape::Point.area(), 0.0);
    }
    #[test]
    fn scales() {
        assert_eq!(
            Shape::Rect { w: 1.0, h: 2.0 }.scaled(3.0),
            Shape::Rect { w: 3.0, h: 6.0 }
        );
        assert_eq!(Shape::Point.scaled(3.0), Shape::Point);
    }
}
