//! # 5.9: A struct that borrows
//!
//! **Fix it: this file does not compile yet**
//!
//! `Highlight` is a view into someone else's text. Add the missing lifetimes.
//!
//! ## Hints
//!
//! 1. A struct that stores a reference must say so in its type.
//! 2. In the `impl` header, the lifetime has to be both declared and used.
//!
//! Check: `cargo ex 5 9`   Run `main`: `cargo ex run 5 9`

struct Highlight {
    source: &str,
    start: usize,
    end: usize,
}

impl Highlight {
    fn new(source: &str, needle: &str) -> Option<Self> {
        let start = source.find(needle)?;
        Some(Highlight {
            source,
            start,
            end: start + needle.len(),
        })
    }

    fn text(&self) -> &str {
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
