//! # 13.2: When does the work happen?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Each function logs calls to the closure passed to `map`. Predict the logs.
//!
//! ## Hints
//!
//! 1. Adaptors do nothing until a consumer pulls values from them.
//! 2. Items go through the whole chain one at a time, not stage by stage.
//!
//! Check: `cargo ex 13 2`   Run `main`: `cargo ex run 13 2`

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

const UNUSED: &[i32] = &[-1];
const FIRST_TWO: &[i32] = &[-1];
const FIND: &[i32] = &[-1];
const INTERLEAVED: &[i32] = &[-1];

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
