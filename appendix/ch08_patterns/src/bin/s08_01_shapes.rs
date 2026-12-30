//! # Answer 8.1: Enums with data
//!
//! ## Why
//!
//! An enum value is exactly one of its variants. `match` is exhaustive, so adding a variant
//! makes the compiler list every place that needs updating. That's a good reason to avoid a
//! catch-all `_` on your own enums.

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Circle { radius: f64 },
    Rect { w: f64, h: f64 },
    Point,
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rect { w, h } => w * h,
            Shape::Point => 0.0,
        }
    }

    fn scaled(self, k: f64) -> Shape {
        match self {
            Shape::Circle { radius } => Shape::Circle { radius: radius * k },
            Shape::Rect { w, h } => Shape::Rect { w: w * k, h: h * k },
            Shape::Point => Shape::Point,
        }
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
