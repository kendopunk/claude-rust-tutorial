//! # 17.10: Following "next" links
//!
//! **Implement: replace each `todo!()`**
//!
//! Collect the items from all pages by following `a.next` until there is none. Protect against
//! loops and stop after `max_pages`. `fetch` stands for the network.
//!
//! ## Hints
//!
//! 1. Keep a "next URL to visit" variable of type `Option<String>`.
//! 2. A set of visited URLs detects loops.
//!
//! Check: `cargo ex 17 10`   Run `main`: `cargo ex run 17 10`

use scraper::{Html, Selector};
use std::collections::HashSet;

fn crawl(start: &str, max_pages: usize, fetch: impl Fn(&str) -> Option<String>) -> Vec<String> {
    todo!()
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
