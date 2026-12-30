//! # 17.3: Links and attributes
//!
//! **Implement: replace each `todo!()`**
//!
//! Return `(text, href)` for every link that has a non-empty `href`, skipping in-page anchors
//! (`#...`) and `mailto:` links.
//!
//! ## Hints
//!
//! 1. Selectors can test for attributes: `a[href]`.
//! 2. `element.value().attr("href")`, or `element.attr("href")`, gives an `Option<&str>`.
//!
//! Check: `cargo ex 17 3`   Run `main`: `cargo ex run 17 3`

use scraper::{Html, Selector};

fn links(html: &str) -> Vec<(String, String)> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_links() {
        let html = r##"<a href="/a"> A </a><a name="x">no</a><a href="#top">top</a>
            <a href="mailto:a@b.c">mail</a><a href="">empty</a><a href="https://b.org/"><b>B</b></a>"##;
        let expected =
            [("A", "/a"), ("B", "https://b.org/")].map(|(t, h)| (t.to_string(), h.to_string()));
        assert_eq!(links(html), expected);
    }
}
