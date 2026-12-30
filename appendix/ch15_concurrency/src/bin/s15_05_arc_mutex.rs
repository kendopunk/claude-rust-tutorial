//! # Answer 15.5: Shared mutable state
//!
//! ## Why
//!
//! Counting locally and then merging under one short lock keeps contention low. At the end the
//! `Arc` has a single owner again, so the map can be moved out with `into_inner`. A scoped
//! thread with a plain `&Mutex` is even simpler.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn word_counts(texts: Vec<String>) -> HashMap<String, usize> {
    let totals = Arc::new(Mutex::new(HashMap::new()));
    let handles: Vec<_> = texts
        .into_iter()
        .map(|text| {
            let totals = Arc::clone(&totals);
            thread::spawn(move || {
                let mut local: HashMap<String, usize> = HashMap::new();
                for word in text.split_whitespace() {
                    *local.entry(word.to_string()).or_default() += 1;
                }
                let mut totals = totals.lock().unwrap();
                for (word, n) in local {
                    *totals.entry(word).or_default() += n;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    Arc::into_inner(totals)
        .expect("all threads are done")
        .into_inner()
        .unwrap()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let texts = (0..8).map(|i| format!("a b a w{i}")).collect();
        let c = word_counts(texts);
        assert_eq!((c["a"], c["b"], c["w3"], c.len()), (16, 8, 1, 10));
    }
}
