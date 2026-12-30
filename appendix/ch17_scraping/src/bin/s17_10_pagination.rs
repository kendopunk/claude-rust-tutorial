//! # Answer 17.10: Following "next" links
//!
//! ## Why
//!
//! Passing `fetch` as a closure makes the crawler testable without a network. Always limit a
//! crawl twice, by visited set and by page limit: misconfigured sites do have endless "next"
//! links.

use scraper::{Html, Selector};
use std::collections::HashSet;

fn crawl(start: &str, max_pages: usize, fetch: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let items = Selector::parse("li").expect("valid selector");
    let next_link = Selector::parse("a.next[href]").expect("valid selector");
    let mut found = vec![];
    let mut visited = HashSet::new();
    let mut next = Some(start.to_string());
    while let Some(url) = next {
        if visited.len() == max_pages || !visited.insert(url.clone()) {
            break;
        }
        let Some(html) = fetch(&url) else { break };
        let page = Html::parse_document(&html);
        found.extend(page.select(&items).map(|li| li.text().collect::<String>()));
        next = page
            .select(&next_link)
            .next()
            .and_then(|a| a.attr("href"))
            .map(String::from);
    }
    found
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(url: &str) -> Option<String> {
        let (items, next) = match url {
            "/1" => ("<li>a</li><li>b</li>", "/2"),
            "/2" => ("<li>c</li>", "/3"),
            "/3" => ("<li>d</li>", ""),
            "/loop" => ("<li>x</li>", "/loop"),
            _ => return None,
        };
        let next = if next.is_empty() {
            String::new()
        } else {
            format!("<a class='next' href='{next}'>next</a>")
        };
        Some(format!("<ul>{items}</ul>{next}"))
    }
    #[test]
    fn follows() {
        assert_eq!(crawl("/1", 10, site), ["a", "b", "c", "d"]);
        assert_eq!(crawl("/1", 2, site), ["a", "b", "c"]);
    }
    #[test]
    fn stops() {
        assert_eq!(crawl("/loop", 10, site), ["x"]);
        assert!(crawl("/missing", 10, site).is_empty());
    }
}
