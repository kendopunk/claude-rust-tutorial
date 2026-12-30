//! # 14.1: Types of infinite size
//!
//! **Fix it: this file does not compile yet**
//!
//! Give `List` a finite size, then adjust `sum` and `list` accordingly.
//!
//! ## Hints
//!
//! 1. How many bytes would a `List` need if each one contains another one inline?
//!
//! Check: `cargo ex 14 1`   Run `main`: `cargo ex run 14 1`

#[derive(Debug)]
enum List {
    Cons(i32, List),
    Nil,
}

use List::{Cons, Nil};

fn sum(list: &List) -> i32 {
    match list {
        Cons(value, rest) => value + sum(rest),
        Nil => 0,
    }
}

fn list(values: &[i32]) -> List {
    match values {
        [] => Nil,
        [first, rest @ ..] => Cons(*first, list(rest)),
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum(&list(&[1, 2, 3])), 6);
        assert_eq!(sum(&Nil), 0);
    }
}
