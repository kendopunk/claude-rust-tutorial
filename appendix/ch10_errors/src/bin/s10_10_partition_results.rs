//! # Answer 10.10: Keeping the good and the bad
//!
//! ## Why
//!
//! A loop with two vectors is the clearest. `partition(Result::is_ok)` works too, but leaves
//! you with wrapped values to unwrap afterwards. `itertools::partition_map` does it in one
//! step.

fn parse_all<'a>(lines: &[&'a str]) -> (Vec<i32>, Vec<&'a str>) {
    let (mut good, mut bad) = (vec![], vec![]);
    for line in lines {
        match line.parse() {
            Ok(n) => good.push(n),
            Err(_) => bad.push(*line),
        }
    }
    (good, bad)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_out() {
        assert_eq!(parse_all(&["1", "x", "3", ""]), (vec![1, 3], vec!["x", ""]));
        assert_eq!(parse_all(&[]), (vec![], vec![]));
    }
}
