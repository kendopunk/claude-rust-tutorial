//! # Answer 13.2: When does the work happen?
//!
//! ## Why
//!
//! `unused` builds a chain that nobody drives: []. `first_two` pulls just two items: [1, 2].
//! `find` stops at the first match: 1, 2, 3 are mapped to 10, 20, 30 and 30 > 25 ends it.
//! `interleaved` shows that one item goes through both stages before the next begins: [1, 101,
//! 2, 102].

use std::cell::RefCell;

type Log = RefCell<Vec<i32>>;

fn unused(log: &Log) {
    let _ = (1..=3).map(|x| log.borrow_mut().push(x));
}

fn first_two(log: &Log) {
    let _: Vec<i32> = (1..=5)
        .map(|x| {
            log.borrow_mut().push(x);
            x
        })
        .take(2)
        .collect();
}

fn find(log: &Log) {
    (1..=5)
        .map(|x| {
            log.borrow_mut().push(x);
            x * 10
        })
        .find(|&x| x > 25);
}

fn interleaved(log: &Log) {
    (1..=2)
        .inspect(|x| log.borrow_mut().push(*x))
        .map(|x| x + 100)
        .for_each(|x| log.borrow_mut().push(x));
}

const UNUSED: &[i32] = &[];
const FIRST_TWO: &[i32] = &[1, 2];
const FIND: &[i32] = &[1, 2, 3];
const INTERLEAVED: &[i32] = &[1, 101, 2, 102];

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(f: fn(&Log)) -> Vec<i32> {
        let log = Log::default();
        f(&log);
        log.into_inner()
    }
    #[test]
    fn predictions() {
        assert!(run(unused) == UNUSED, "unused");
        assert!(run(first_two) == FIRST_TWO, "first_two");
        assert!(run(find) == FIND, "find");
        assert!(run(interleaved) == INTERLEAVED, "interleaved");
    }
}
