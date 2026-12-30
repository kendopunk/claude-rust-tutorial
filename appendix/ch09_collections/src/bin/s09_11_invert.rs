//! # Answer 9.11: Inverting a multimap
//!
//! ## Why
//!
//! The result borrows from the input, so no string is copied. `BTreeMap` + `BTreeSet` give
//! deterministic order for output and tests, at the cost of O(log n) operations.

use std::collections::{BTreeMap, BTreeSet, HashMap};

fn by_course(enrolled: &HashMap<String, Vec<String>>) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut out: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (student, courses) in enrolled {
        for course in courses {
            out.entry(course).or_default().insert(student);
        }
    }
    out
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverts() {
        let input = HashMap::from([
            (
                "bo".to_string(),
                vec!["math".to_string(), "art".to_string()],
            ),
            ("al".to_string(), vec!["math".to_string()]),
        ]);
        let out = by_course(&input);
        let flat: Vec<(&str, Vec<&str>)> = out
            .into_iter()
            .map(|(c, s)| (c, s.into_iter().collect()))
            .collect();
        assert_eq!(flat, [("art", vec!["bo"]), ("math", vec!["al", "bo"])]);
    }
}
