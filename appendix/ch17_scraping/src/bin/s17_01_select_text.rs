//! # Answer 17.1: Finding an element
//!
//! ## Why
//!
//! `text()` yields every text node beneath the element, so `<h1>A <em>B</em></h1>` is two
//! pieces. Collecting and normalizing whitespace is nearly always needed, since HTML source
//! formatting leaks into the text.

use scraper::{Html, Selector};

fn heading(html: &str) -> Option<String> {
    let page = Html::parse_document(html);
    let h1 = Selector::parse("h1").expect("valid selector");
    let text: String = page.select(&h1).next()?.text().collect();
    Some(text.split_whitespace().collect::<Vec<_>>().join(" "))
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
