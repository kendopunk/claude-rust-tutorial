//! # Answer 13.5: Run-length encoding with fold
//!
//! ## Why
//!
//! `fold` threads an owned accumulator through the iteration. A match guard on `last_mut()`
//! picks the case. With slices, `chunk_by` makes this even shorter (exercise 15).

fn encode(text: &str) -> Vec<(char, usize)> {
    text.chars().fold(Vec::new(), |mut runs, c| {
        match runs.last_mut() {
            Some((last, count)) if *last == c => *count += 1,
            _ => runs.push((c, 1)),
        }
        runs
    })
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes() {
        assert_eq!(encode("aaabcc"), [('a', 3), ('b', 1), ('c', 2)]);
        assert_eq!(encode("aba"), [('a', 1), ('b', 1), ('a', 1)]);
        assert!(encode("").is_empty());
    }
}
