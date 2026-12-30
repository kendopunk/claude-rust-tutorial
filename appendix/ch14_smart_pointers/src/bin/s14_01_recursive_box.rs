//! # Answer 14.1: Types of infinite size
//!
//! ## Why
//!
//! A `Box` is one pointer wide regardless of what it points to, which breaks the infinite
//! recursion. `sum(rest)` accepts a `&Box<List>` because of deref coercion.

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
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
        [first, rest @ ..] => Cons(*first, Box::new(list(rest))),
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
