//! # Answer 4.3: A loop that eats its vector
//!
//! ## Why
//!
//! `for name in names` consumes the vector. `for name in &names` iterates over `&String` and
//! leaves the vector usable afterwards.

fn summary(names: Vec<String>) -> String {
    let mut letters = 0;
    for name in &names {
        letters += name.len();
    }
    format!("{} names, {letters} letters", names.len())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes() {
        assert_eq!(
            summary(vec!["Al".into(), "Bea".into()]),
            "2 names, 5 letters"
        );
    }
}
