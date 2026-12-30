//! # Answer 5.5: Annotating lifetimes
//!
//! ## Why
//!
//! `longest` may return either argument, so both share `'a`. `first_or` never returns `label`,
//! so giving that parameter its own (elided) lifetime lets callers pass a short-lived label.
//! The test depends on that.

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

fn first_or<'a>(items: &'a [String], default: &'a str, label: &str) -> &'a str {
    println!("looking up {label}");
    items.first().map_or(default, |s| s.as_str())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_longest() {
        assert_eq!(longest("ab", "abc"), "abc");
        assert_eq!(longest("ab", "cd"), "ab");
    }
    #[test]
    fn label_can_be_short_lived() {
        let items = vec!["x".to_string()];
        let found = {
            let label = String::from("temporary");
            first_or(&items, "none", &label)
        };
        assert_eq!(found, "x");
        assert_eq!(first_or(&[], "none", ""), "none");
    }
}
