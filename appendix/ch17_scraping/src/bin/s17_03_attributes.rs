//! # Answer 17.3: Links and attributes
//!
//! ## Why
//!
//! `a[href]` rules out anchors with no target. Attribute values borrow from the parsed
//! document, so they must be turned into `String`s before the document goes away.

use scraper::{Html, Selector};

fn links(html: &str) -> Vec<(String, String)> {
    let page = Html::parse_document(html);
    let anchors = Selector::parse("a[href]").expect("valid selector");
    page.select(&anchors)
        .filter_map(|a| {
            let href = a.value().attr("href")?.trim();
            if href.is_empty() || href.starts_with('#') || href.starts_with("mailto:") {
                return None;
            }
            Some((
                a.text().collect::<String>().trim().to_string(),
                href.to_string(),
            ))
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
    fn finds_links() {
        let html = r##"<a href="/a"> A </a><a name="x">no</a><a href="#top">top</a>
            <a href="mailto:a@b.c">mail</a><a href="">empty</a><a href="https://b.org/"><b>B</b></a>"##;
        let expected =
            [("A", "/a"), ("B", "https://b.org/")].map(|(t, h)| (t.to_string(), h.to_string()));
        assert_eq!(links(html), expected);
    }
}
