//! # 17.6: Coping with incomplete data
//!
//! **Implement: replace each `todo!()`**
//!
//! Every article has a title, or is skipped. The author and date are optional; an empty author
//! counts as missing. The date is in the `datetime` attribute of `<time>`.
//!
//! ## Hints
//!
//! 1. Write a small helper that finds the first match inside an element and returns its
//!    cleaned-up text as an `Option`.
//! 2. Within a function that returns `Option`, `?` skips an article with no title.
//!
//! Check: `cargo ex 17 6`   Run `main`: `cargo ex run 17 6`

use scraper::{ElementRef, Html, Selector};

#[derive(Debug, PartialEq)]
struct Article {
    title: String,
    author: Option<String>,
    date: Option<String>,
}

fn articles(html: &str) -> Vec<Article> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_gaps() {
        let html = r#"
            <article><h2>One</h2><span class="author"> Ann </span><time datetime="2024-05-01">May 1</time></article>
            <article><h2>Two</h2><span class="author"> </span><time>yesterday</time></article>
            <article><span class="author">Bo</span></article>"#;
        assert_eq!(
            articles(html),
            [
                Article {
                    title: "One".into(),
                    author: Some("Ann".into()),
                    date: Some("2024-05-01".into())
                },
                Article {
                    title: "Two".into(),
                    author: None,
                    date: None
                },
            ]
        );
    }
}
