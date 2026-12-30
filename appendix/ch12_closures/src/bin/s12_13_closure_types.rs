//! # Answer 12.13: Every closure is its own type
//!
//! ## Why
//!
//! `Box<dyn Fn>` unifies any closures, including capturing ones. Closures that capture nothing
//! coerce to `fn` pointers, which need no allocation. An explicit type annotation triggers the
//! coercion.

fn pick(negate: bool, n: i32) -> Box<dyn Fn(i32) -> i32> {
    if negate {
        Box::new(move |x| n - x)
    } else {
        Box::new(move |x| n + x)
    }
}

fn table(op: &str, a: i32, b: i32) -> Option<i32> {
    let ops: [(&str, fn(i32, i32) -> i32); 3] = [
        ("+", |a, b| a + b),
        ("-", |a, b| a - b),
        ("max", |a, b| a.max(b)),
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
