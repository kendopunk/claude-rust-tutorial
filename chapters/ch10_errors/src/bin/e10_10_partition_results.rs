//! # 10.10: Keeping the good and the bad
//!
//! **Implement: replace each `todo!()`**
//!
//! Process every line. Return all the parsed numbers and all the lines that failed, rather than
//! stopping at the first failure.
//!
//! ## Hints
//!
//! 1. Collecting into `Result` short-circuits, which is no good here.
//! 2. A plain loop with `match` is a perfectly good answer.
//!
//! Check: `cargo ex 10 10`   Run `main`: `cargo ex run 10 10`

fn parse_all<'a>(lines: &[&'a str]) -> (Vec<i32>, Vec<&'a str>) {
    todo!()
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
