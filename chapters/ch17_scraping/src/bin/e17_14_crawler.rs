//! # 17.14: A breadth-first crawler
//!
//! **Implement: replace each `todo!()`**
//!
//! Crawl a site breadth-first from `start`, up to `max_depth` links away. Return each page's
//! URL and title in the order visited. Pages that can't be fetched are skipped. Never fetch a
//! URL twice.
//!
//! ## Hints
//!
//! 1. A queue of `(url, depth)` gives breadth-first order.
//! 2. Mark URLs as seen when you *enqueue* them, not when you visit them. Why?
//!
//! Check: `cargo ex 17 14`   Run `main`: `cargo ex run 17 14`

use scraper::{Html, Selector};
use std::collections::{HashSet, VecDeque};

trait Fetcher {
    fn fetch(&self, url: &str) -> Option<String>;
}

fn crawl(site: &impl Fetcher, start: &str, max_depth: usize) -> Vec<(String, String)> {
    todo!()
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
