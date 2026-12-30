//! # 17.7: Resolving relative links
//!
//! **Implement: replace each `todo!()`**
//!
//! Resolve links against the page's URL, keep only http(s) links on the same host, drop
//! fragments, and remove duplicates while keeping the order.
//!
//! ## Hints
//!
//! 1. `Url::join` implements the rules for `/x`, `../x`, `?q` and absolute links.
//! 2. `set_fragment(None)` removes the `#...` part.
//!
//! Check: `cargo ex 17 7`   Run `main`: `cargo ex run 17 7`

use std::collections::HashSet;
use url::Url;

fn resolve(base: &Url, hrefs: &[&str]) -> Vec<Url> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves() {
        let base = Url::parse("https://example.org/blog/post/").unwrap();
        let hrefs = [
            "next",
            "../about#team",
            "/",
            "/blog/about",
            "https://example.org/",
            "https://other.org/x",
            "mailto:a@example.org",
            "?page=2",
            "https://[bad",
        ];
        let out: Vec<String> = resolve(&base, &hrefs).iter().map(Url::to_string).collect();
        assert_eq!(
            out,
            [
                "https://example.org/blog/post/next",
                "https://example.org/blog/about",
                "https://example.org/",
                "https://example.org/blog/post/?page=2",
            ]
        );
    }
}
