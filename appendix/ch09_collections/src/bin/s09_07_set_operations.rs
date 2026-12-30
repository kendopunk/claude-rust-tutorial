//! # Answer 9.7: Set algebra
//!
//! ## Why
//!
//! `new.difference(&old)` reads as "in new but not in old"; the order of the operands matters.
//! With `BTreeSet` the results are already sorted. For owned sets there are operators too: `&a
//! - &b`, `&a & &b`.

use std::collections::BTreeSet;

type Diff<'a> = (Vec<&'a str>, Vec<&'a str>, Vec<&'a str>);

fn diff<'a>(old: &BTreeSet<&'a str>, new: &BTreeSet<&'a str>) -> Diff<'a> {
    (
        new.difference(old).copied().collect(),
        old.difference(new).copied().collect(),
        old.intersection(new).copied().collect(),
    )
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
