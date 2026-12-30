//! # Answer 1.10: Functions as values
//!
//! ## Why
//!
//! A function's name coerces to a function pointer, `fn(i32) -> i32`. In `pick` each function
//! item has its own unique zero-sized type; the declared return type makes them coerce to the
//! common pointer type.

fn inc(x: i32) -> i32 {
    x + 1
}

fn double(x: i32) -> i32 {
    x * 2
}

fn apply_n(f: fn(i32) -> i32, n: usize, start: i32) -> i32 {
    let mut value = start;
    for _ in 0..n {
        value = f(value);
    }
    value
}

fn pick(op: char) -> Option<fn(i32) -> i32> {
    match op {
        '+' => Some(inc),
        '*' => Some(double),
        _ => None,
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies() {
        assert_eq!(apply_n(double, 5, 1), 32);
        assert_eq!(apply_n(inc, 0, 7), 7);
    }
    #[test]
    fn picks() {
        assert_eq!(pick('+').unwrap()(1), 2);
        assert_eq!(apply_n(pick('*').unwrap(), 2, 3), 12);
        assert!(pick('?').is_none());
    }
}
