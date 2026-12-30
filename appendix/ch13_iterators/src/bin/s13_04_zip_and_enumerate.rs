//! # Answer 13.4: Walking in parallel
//!
//! ## Why
//!
//! `zip` silently truncates, so lengths must be compared separately (in chars, not bytes).
//! `itertools::zip_eq` panics instead.

fn hamming(a: &str, b: &str) -> Option<usize> {
    if a.chars().count() != b.chars().count() {
        return None;
    }
    Some(a.chars().zip(b.chars()).filter(|(x, y)| x != y).count())
}

fn positions(values: &[i32], needle: i32) -> Vec<usize> {
    values
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| (v == needle).then_some(i))
        .collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances() {
        assert_eq!(hamming("karolin", "kathrin"), Some(3));
        assert_eq!(hamming("é", "e"), Some(1));
        assert_eq!(hamming("ab", "abc"), None);
    }
    #[test]
    fn finds_positions() {
        assert_eq!(positions(&[7, 1, 7], 7), [0, 2]);
    }
}
