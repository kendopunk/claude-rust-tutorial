//! # Answer 9.3: Grouping by a key
//!
//! ## Why
//!
//! The sorted letters are a canonical key. "Group by" is always
//! `entry(key).or_default().push(item)`. A final sort is required because `HashMap` iteration
//! order is random.

use std::collections::HashMap;

fn group_anagrams<'a>(words: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut groups: HashMap<Vec<char>, Vec<&str>> = HashMap::new();
    for word in words {
        let mut key: Vec<char> = word.chars().collect();
        key.sort_unstable();
        groups.entry(key).or_default().push(word);
    }
    let mut out: Vec<_> = groups.into_values().collect();
    for group in &mut out {
        group.sort_unstable();
    }
    out.sort_unstable();
    out
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups() {
        assert_eq!(
            group_anagrams(&["tea", "tan", "eat", "bat", "ate", "nat"]),
            vec![vec!["ate", "eat", "tea"], vec!["bat"], vec!["nat", "tan"]]
        );
    }
}
