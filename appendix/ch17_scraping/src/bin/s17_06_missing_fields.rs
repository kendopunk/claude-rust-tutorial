//! # Answer 17.6: Coping with incomplete data
//!
//! ## Why
//!
//! Real pages are irregular, so decide per field whether it's required (`?`) or optional (keep
//! the `Option`). A helper keeps the main function readable.

use scraper::{ElementRef, Html, Selector};

#[derive(Debug, PartialEq)]
struct Article {
    title: String,
    author: Option<String>,
    date: Option<String>,
}

fn articles(html: &str) -> Vec<Article> {
    fn text_of(parent: ElementRef, css: &str) -> Option<String> {
        let selector = Selector::parse(css).expect("valid selector");
        let text: String = parent.select(&selector).next()?.text().collect();
        let text = text.trim();
        (!text.is_empty()).then(|| text.to_string())
    }

    let page = Html::parse_document(html);
    let article = Selector::parse("article").expect("valid selector");
    let time = Selector::parse("time[datetime]").expect("valid selector");
    page.select(&article)
        .filter_map(|a| {
            Some(Article {
                title: text_of(a, "h2")?,
                author: text_of(a, ".author"),
                date: a
                    .select(&time)
                    .next()
                    .and_then(|t| t.attr("datetime"))
                    .map(String::from),
            })
        })
        .collect()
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
