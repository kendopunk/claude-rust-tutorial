//! # 8.4: Replacing match with combinators
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement each function as a single expression using `Option` methods, with no `match` or
//! `if let`.
//!
//! ## Hints
//!
//! 1. `map` transforms, `and_then` chains something that may itself give `None`, `filter` can
//!    discard.
//! 2. For the last one, look at `zip`.
//!
//! Check: `cargo ex 8 4`   Run `main`: `cargo ex run 8 4`

/// The first character, uppercased (ASCII).
fn initial(name: Option<&str>) -> Option<char> {
    todo!()
}

/// The parsed port, if it is at least 1024.
fn user_port(text: &str) -> Option<u16> {
    todo!()
}

/// The area, if both sides are known.
fn area(w: Option<u32>, h: Option<u32>) -> Option<u32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials() {
        assert_eq!(initial(Some("ann")), Some('A'));
        assert_eq!(initial(Some("")), None);
        assert_eq!(initial(None), None);
    }
    #[test]
    fn ports() {
        assert_eq!(user_port("8080"), Some(8080));
        assert_eq!(user_port("80"), None);
        assert_eq!(user_port("x"), None);
    }
    #[test]
    fn areas() {
        assert_eq!(area(Some(2), Some(3)), Some(6));
        assert_eq!(area(Some(2), None), None);
    }
}
