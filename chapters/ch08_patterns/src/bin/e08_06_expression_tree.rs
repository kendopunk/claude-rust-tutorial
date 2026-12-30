//! # 8.6: Recursive enums
//!
//! **Implement: replace each `todo!()`**
//!
//! Evaluate an expression tree. Division by zero gives `None`, which must propagate from any
//! depth.
//!
//! ## Hints
//!
//! 1. Why are the operands boxed? What size would the enum be otherwise?
//! 2. `?` works on `Option` in functions that return `Option`.
//!
//! Check: `cargo ex 8 6`   Run `main`: `cargo ex run 8 6`

enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> Option<i64> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use Expr::*;
    fn n(v: i64) -> Box<Expr> {
        Box::new(Num(v))
    }
    #[test]
    fn evaluates() {
        // (2 + 3) * 4 / 2
        let e = Div(Box::new(Mul(Box::new(Add(n(2), n(3))), n(4))), n(2));
        assert_eq!(eval(&e), Some(10));
    }
    #[test]
    fn division_by_zero_propagates() {
        assert_eq!(eval(&Add(n(1), Box::new(Div(n(1), n(0))))), None);
    }
}
