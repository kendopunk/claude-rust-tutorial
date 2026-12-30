//! # Answer 17.7: Resolving relative links
//!
//! ## Why
//!
//! Never glue URLs together with `format!`: `join` handles all the relative forms and
//! normalizes. Without dropping fragments, `/a` and `/a#top` would count as two pages. Invalid
//! links are simply skipped here.

use std::collections::HashSet;
use url::Url;

fn resolve(base: &Url, hrefs: &[&str]) -> Vec<Url> {
    let mut seen = HashSet::new();
    hrefs
        .iter()
        .filter_map(|href| {
            let mut url = base.join(href).ok()?;
            url.set_fragment(None);
            Some(url)
        })
        .filter(|url| matches!(url.scheme(), "http" | "https") && url.host() == base.host())
        .filter(|url| seen.insert(url.clone()))
        .collect()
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
