//! # Answer 8.4: Replacing match with combinators
//!
//! ## Why
//!
//! `and_then` is "flat map" and avoids `Option<Option<T>>`. Combinators suit short pipelines;
//! when the closures grow or need `?`, a `match` or `let else` usually reads better.

/// The first character, uppercased (ASCII).
fn initial(name: Option<&str>) -> Option<char> {
    name.and_then(|n| n.chars().next())
        .map(|c| c.to_ascii_uppercase())
}

/// The parsed port, if it is at least 1024.
fn user_port(text: &str) -> Option<u16> {
    text.parse().ok().filter(|&p| p >= 1024)
}

/// The area, if both sides are known.
fn area(w: Option<u32>, h: Option<u32>) -> Option<u32> {
    w.zip(h).map(|(w, h)| w * h)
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
