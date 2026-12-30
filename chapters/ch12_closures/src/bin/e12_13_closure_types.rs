//! # 12.13: Every closure is its own type
//!
//! **Fix it: this file does not compile yet**
//!
//! Both functions try to treat two closures as one type. Fix `pick` with a heap allocation. Fix
//! `table` *without* any, noting that its closures capture nothing.
//!
//! ## Hints
//!
//! 1. Two closures have different types even if they're written identically.
//! 2. A non-capturing closure can coerce to something else that is thin and `Copy`.
//!
//! Check: `cargo ex 12 13`   Run `main`: `cargo ex run 12 13`

fn pick(negate: bool, n: i32) -> impl Fn(i32) -> i32 {
    if negate {
        move |x| n - x
    } else {
        move |x| n + x
    }
}

fn table(op: &str, a: i32, b: i32) -> Option<i32> {
    let ops = [
        ("+", |a, b| a + b),
        ("-", |a, b| a - b),
        ("max", |a: i32, b| a.max(b)),
    ];
    ops.iter()
        .find(|(name, _)| *name == op)
        .map(|(_, f)| f(a, b))
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks() {
        assert_eq!((pick(true, 10)(3), pick(false, 10)(3)), (7, 13));
    }
    #[test]
    fn looks_up() {
        assert_eq!(table("max", 3, 8), Some(8));
        assert_eq!(table("-", 3, 8), Some(-5));
        assert_eq!(table("?", 3, 8), None);
    }
}
