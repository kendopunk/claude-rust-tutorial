//! # Answer 17.14: A breadth-first crawler
//!
//! ## Why
//!
//! Marking on enqueue prevents the same URL from being queued by several pages. The start page
//! has depth 0. The `Fetcher` trait separates crawling logic from the network, so it's
//! testable.

use scraper::{Html, Selector};
use std::collections::{HashSet, VecDeque};

trait Fetcher {
    fn fetch(&self, url: &str) -> Option<String>;
}

fn crawl(site: &impl Fetcher, start: &str, max_depth: usize) -> Vec<(String, String)> {
    let title = Selector::parse("title").expect("valid selector");
    let anchors = Selector::parse("a[href]").expect("valid selector");
    let mut seen = HashSet::from([start.to_string()]);
    let mut queue = VecDeque::from([(start.to_string(), 0)]);
    let mut visited = vec![];
    while let Some((url, depth)) = queue.pop_front() {
        let Some(html) = site.fetch(&url) else {
            continue;
        };
        let page = Html::parse_document(&html);
        if depth < max_depth {
            for href in page.select(&anchors).filter_map(|a| a.attr("href")) {
                if seen.insert(href.to_string()) {
                    queue.push_back((href.to_string(), depth + 1));
                }
            }
        }
        let title = page
            .select(&title)
            .next()
            .map(|t| t.text().collect())
            .unwrap_or_default();
        visited.push((url, title));
    }
    visited
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;
    #[derive(Default)]
    struct FakeSite(RefCell<Vec<String>>);
    impl Fetcher for FakeSite {
        fn fetch(&self, url: &str) -> Option<String> {
            self.0.borrow_mut().push(url.to_string());
            let (title, links): (_, &[&str]) = match url {
                "/" => ("Home", &["/a", "/b", "/gone"]),
                "/a" => ("A", &["/", "/b", "/deep"]),
                "/b" => ("B", &["/a"]),
                "/deep" => ("Deep", &["/deeper"]),
                "/deeper" => ("Deeper", &[]),
                _ => return None,
            };
            let links: String = links
                .iter()
                .map(|l| format!("<a href='{l}'>x</a>"))
                .collect();
            Some(format!("<title>{title}</title>{links}"))
        }
    }
    #[test]
    fn breadth_first() {
        let site = FakeSite::default();
        let pages = crawl(&site, "/", 2);
        let titles: Vec<&str> = pages.iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(titles, ["Home", "A", "B", "Deep"]);
        assert_eq!(
            *site.0.borrow(),
            ["/", "/a", "/b", "/gone", "/deep"],
            "each URL once"
        );
    }
}
