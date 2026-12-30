//! # 4.6: Taking an element out of a Vec
//!
//! **Fix it: this file does not compile yet**
//!
//! Indexing a vector can't move the element out. Make `pick` return the owned element without
//! cloning. The order of the remaining elements doesn't matter, so pick the O(1) approach. An
//! out-of-range index must give `None`.
//!
//! ## Hints
//!
//! 1. Moving out by index would leave a hole. Which `Vec` methods plug it?
//! 2. Compare the documentation of `remove` with its faster relative.
//!
//! Check: `cargo ex 4 6`   Run `main`: `cargo ex run 4 6`

fn pick(cards: &mut Vec<String>, index: usize) -> Option<String> {
    if index < cards.len() {
        Some(cards[index])
    } else {
        None
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks() {
        let mut cards: Vec<String> = ["a", "b", "c", "d"].map(String::from).to_vec();
        assert_eq!(pick(&mut cards, 1).as_deref(), Some("b"));
        assert_eq!(pick(&mut cards, 3), None);
        cards.sort();
        assert_eq!(cards, ["a", "c", "d"]);
    }
}
