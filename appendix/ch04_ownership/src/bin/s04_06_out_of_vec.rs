//! # Answer 4.6: Taking an element out of a Vec
//!
//! ## Why
//!
//! `v[i]` is a place behind a borrow, so moving out is an error (E0507). `remove` shifts
//! everything after the hole, O(n). `swap_remove` fills it with the last element, O(1), but
//! reorders. Both panic if out of range, hence the length check.

fn pick(cards: &mut Vec<String>, index: usize) -> Option<String> {
    if index < cards.len() {
        Some(cards.swap_remove(index))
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
