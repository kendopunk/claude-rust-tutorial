//! # Answer 9.10: Sorting a map by value
//!
//! ## Why
//!
//! `sort_by_key(|&(name, score)| (Reverse(score), name))` expresses "descending, then
//! ascending". With borrowed `String` keys, `sort_by_key` often hits lifetime trouble; here the
//! items are `&str` copies, so it's fine.

use std::cmp::Reverse;
use std::collections::HashMap;

fn leaders(scores: &HashMap<String, u32>, n: usize) -> Vec<(&str, u32)> {
    let mut entries: Vec<(&str, u32)> = scores.iter().map(|(k, &v)| (k.as_str(), v)).collect();
    entries.sort_by_key(|&(name, score)| (Reverse(score), name));
    entries.truncate(n);
    entries
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks() {
        let s: HashMap<String, u32> = [("bo", 5), ("al", 5), ("cy", 9), ("di", 1)]
            .map(|(k, v)| (k.to_string(), v))
            .into();
        assert_eq!(leaders(&s, 3), [("cy", 9), ("al", 5), ("bo", 5)]);
        assert_eq!(leaders(&s, 10).len(), 4);
    }
}
