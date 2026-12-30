//! # Answer 12.2: Returning closures
//!
//! ## Why
//!
//! `impl Fn(..)` in return position hides one concrete unnameable type. `move` is needed so the
//! closure owns its data instead of borrowing dead locals.

fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn between<T: PartialOrd>(lo: T, hi: T) -> impl Fn(&T) -> bool {
    move |x| *x >= lo && *x <= hi
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        let add5 = adder(5);
        assert_eq!((add5(1), add5(-5)), (6, 0));
    }
    #[test]
    fn filters() {
        let v: Vec<i32> = (0..10).filter(between(3, 5)).collect();
        assert_eq!(v, [3, 4, 5]);
        assert!(between("a".to_string(), "c".to_string())(&"b".to_string()));
    }
}
