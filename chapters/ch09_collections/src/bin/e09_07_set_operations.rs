//! # 9.7: Set algebra
//!
//! **Implement: replace each `todo!()`**
//!
//! Compare two permission sets. Return `(added, removed, kept)`, each sorted.
//!
//! ## Hints
//!
//! 1. `BTreeSet` has methods for difference and intersection, and its iterators are ordered.
//! 2. The operations return lazy iterators over references.
//!
//! Check: `cargo ex 9 7`   Run `main`: `cargo ex run 9 7`

use std::collections::BTreeSet;

type Diff<'a> = (Vec<&'a str>, Vec<&'a str>, Vec<&'a str>);

fn diff<'a>(old: &BTreeSet<&'a str>, new: &BTreeSet<&'a str>) -> Diff<'a> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs() {
        let old = BTreeSet::from(["read", "write", "admin"]);
        let new = BTreeSet::from(["read", "write", "share", "audit"]);
        assert_eq!(
            diff(&old, &new),
            (vec!["audit", "share"], vec!["admin"], vec!["read", "write"])
        );
    }
}
