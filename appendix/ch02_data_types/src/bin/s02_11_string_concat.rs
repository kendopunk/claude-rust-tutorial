//! # Answer 2.11: String versus &str
//!
//! ## Why
//!
//! `Add` is implemented for `String + &str`: it reuses the left buffer and copies the right
//! side in. `&str + &str` would have to allocate invisibly, so it isn't provided. `format!` is
//! the usual readable choice. A literal must be turned into a `String` explicitly.

fn full_name(first: &str, last: &str) -> String {
    format!("{first} {last}")
}

fn or_anonymous(name: Option<String>) -> String {
    match name {
        Some(n) => n,
        None => "anonymous".to_string(),
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins() {
        assert_eq!(full_name("Ada", "Lovelace"), "Ada Lovelace");
    }
    #[test]
    fn defaults() {
        assert_eq!(or_anonymous(None), "anonymous");
        assert_eq!(or_anonymous(Some("Bo".into())), "Bo");
    }
}
