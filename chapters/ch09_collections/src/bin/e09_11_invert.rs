//! # 9.11: Inverting a multimap
//!
//! **Implement: replace each `todo!()`**
//!
//! Given student -> courses, produce course -> students, with the students sorted. Use a map
//! that iterates in key order.
//!
//! ## Hints
//!
//! 1. Both loops borrow from the input, so the output can hold `&str`s.
//! 2. A sorted set as the value type sorts for you.
//!
//! Check: `cargo ex 9 11`   Run `main`: `cargo ex run 9 11`

use std::collections::{BTreeMap, BTreeSet, HashMap};

fn by_course(enrolled: &HashMap<String, Vec<String>>) -> BTreeMap<&str, BTreeSet<&str>> {
    todo!()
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
