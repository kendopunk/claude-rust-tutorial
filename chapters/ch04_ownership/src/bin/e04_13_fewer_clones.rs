//! # 4.13: Spend at most one clone
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `enroll` is correct, but it clones `Record` three times. Get it down to exactly one.
//!
//! ## Hints
//!
//! 1. Walk through each clone and ask whether the original is used again afterwards.
//! 2. The last use of a value can always be a move.
//!
//! Check: `cargo ex 4 13`   Run `main`: `cargo ex run 4 13`

use std::cell::Cell;

thread_local!(static CLONES: Cell<u32> = const { Cell::new(0) });

#[derive(Debug, PartialEq)]
struct Record(String);

impl Clone for Record {
    fn clone(&self) -> Self {
        CLONES.set(CLONES.get() + 1);
        Record(self.0.clone())
    }
}

fn describe(r: Record) -> usize {
    r.0.len()
}

/// Adds `r` to both vectors and returns the length of its text.
fn enroll(r: Record, log: &mut Vec<Record>, list: &mut Vec<Record>) -> usize {
    let n = describe(r.clone());
    log.push(r.clone());
    list.push(r.clone());
    n
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_clone() {
        let (mut log, mut list) = (vec![], vec![]);
        assert_eq!(enroll(Record("abc".into()), &mut log, &mut list), 3);
        assert_eq!((log.len(), list.len()), (1, 1));
        assert_eq!(log, list);
        assert_eq!(CLONES.get(), 1);
    }
}
