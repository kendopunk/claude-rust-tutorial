//! # Answer 8.6: Recursive enums
//!
//! ## Why
//!
//! A recursive type needs indirection to have a finite size. Because `eval` returns `Option`,
//! `?` propagates failure from the subtrees. `checked_div` also covers the `i64::MIN / -1`
//! overflow.

enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(n) => Some(*n),
        Expr::Add(a, b) => Some(eval(a)? + eval(b)?),
        Expr::Mul(a, b) => Some(eval(a)? * eval(b)?),
        Expr::Div(a, b) => eval(a)?.checked_div(eval(b)?),
    }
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
