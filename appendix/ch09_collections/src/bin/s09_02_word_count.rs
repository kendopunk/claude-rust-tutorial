//! # Answer 9.2: Counting with the entry API
//!
//! ## Why
//!
//! `*map.entry(k).or_insert(0) += 1` hashes the key once. Splitting on non-word characters
//! yields empty strings between adjacent separators, hence the filter.

use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    let words = text
        .split(|c: char| !c.is_alphabetic() && c != '\'')
        .filter(|w| !w.is_empty());
    for word in words {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let c = word_count("The cat -- the CAT! -- isn't the dog.");
        assert_eq!(c.len(), 4);
        assert_eq!((c["the"], c["cat"], c["isn't"], c["dog"]), (3, 2, 1, 1));
    }
}
