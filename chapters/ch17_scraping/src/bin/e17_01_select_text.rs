//! # 17.1: Finding an element
//!
//! **Implement: replace each `todo!()`**
//!
//! Extract the page's `<h1>` text, trimmed, with runs of whitespace collapsed to one space.
//! `None` if there's no `<h1>`.
//!
//! ## Hints
//!
//! 1. Parse with `Html::parse_document`, then `select` with a parsed `Selector`.
//! 2. `ElementRef::text()` is an iterator, since text may be spread over child nodes.
//!
//! Check: `cargo ex 17 1`   Run `main`: `cargo ex run 17 1`

use scraper::{Html, Selector};

fn heading(html: &str) -> Option<String> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_heading() {
        assert_eq!(
            heading("<h1>\n  Big <em>red</em>\n fox </h1><h1>2</h1>").as_deref(),
            Some("Big red fox")
        );
        assert_eq!(heading("<p>none</p>"), None);
    }
}
