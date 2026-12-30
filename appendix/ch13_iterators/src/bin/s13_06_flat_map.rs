//! # Answer 13.6: Flattening
//!
//! ## Why
//!
//! The inner closure needs `move` because it borrows `a`, which lives only in the outer
//! closure. Because `Result: IntoIterator`, `flat_map(str::parse)` yields just the successes
//! (`filter_map(|w| w.parse().ok())` is the explicit version).

fn pairs(n: u32) -> Vec<(u32, u32)> {
    (1..=n)
        .flat_map(|a| (a + 1..=n).map(move |b| (a, b)))
        .collect()
}

fn parse_valid(text: &str) -> Vec<i32> {
    text.lines()
        .flat_map(str::split_whitespace)
        .flat_map(str::parse)
        .collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_pairs() {
        assert_eq!(pairs(3), [(1, 2), (1, 3), (2, 3)]);
        assert!(pairs(1).is_empty());
    }
    #[test]
    fn parses() {
        assert_eq!(parse_valid("1 x 2\n\n3 4y -5"), [1, 2, 3, -5]);
    }
}
