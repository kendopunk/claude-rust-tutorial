//! # Answer 4.13: Spend at most one clone
//!
//! ## Why
//!
//! Two owners (the log and the list) need two values, so one clone is unavoidable. `describe`
//! only needs a borrow, and the final use can move the original. Clippy's `redundant_clone` and
//! `needless_pass_by_value` lints help you find such cases.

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

fn describe(r: &Record) -> usize {
    r.0.len()
}

/// Adds `r` to both vectors and returns the length of its text.
fn enroll(r: Record, log: &mut Vec<Record>, list: &mut Vec<Record>) -> usize {
    let n = describe(&r);
    log.push(r.clone());
    list.push(r);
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
