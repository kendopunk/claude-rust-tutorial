//! # 12.2: Returning closures
//!
//! **Implement: replace each `todo!()`**
//!
//! `adder(n)` returns a closure that adds `n`. `between(lo, hi)` returns a predicate for an
//! inclusive range of any comparable type.
//!
//! ## Hints
//!
//! 1. Closure types can't be named. How does the return type describe one anyway?
//! 2. Who has to own the parameters once the function has returned?
//!
//! Check: `cargo ex 12 2`   Run `main`: `cargo ex run 12 2`

// `between` needs a suitable bound on T.
fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |_| todo!()
}

fn between<T: PartialOrd>(lo: T, hi: T) -> impl Fn(&T) -> bool {
    move |_| todo!()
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
