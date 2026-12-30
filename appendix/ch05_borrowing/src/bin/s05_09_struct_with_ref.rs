//! # Answer 5.9: A struct that borrows
//!
//! ## Why
//!
//! `Highlight<'a>` can't outlive the text. `text()` returns `&'a str` rather than a borrow of
//! `self`, so the text stays usable after the `Highlight` is gone; the second test relies on
//! that.

struct Highlight<'a> {
    source: &'a str,
    start: usize,
    end: usize,
}

impl<'a> Highlight<'a> {
    fn new(source: &'a str, needle: &str) -> Option<Self> {
        let start = source.find(needle)?;
        Some(Highlight {
            source,
            start,
            end: start + needle.len(),
        })
    }

    fn text(&self) -> &'a str {
        &self.source[self.start..self.end]
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights() {
        let h = Highlight::new("find the needle here", "needle").unwrap();
        assert_eq!((h.start, h.text()), (9, "needle"));
        assert!(Highlight::new("abc", "z").is_none());
    }
    #[test]
    fn text_outlives_the_highlight() {
        let source = String::from("hay needle hay");
        let text = {
            let h = Highlight::new(&source, "needle").unwrap();
            h.text()
        };
        assert_eq!(text, "needle");
    }
}
