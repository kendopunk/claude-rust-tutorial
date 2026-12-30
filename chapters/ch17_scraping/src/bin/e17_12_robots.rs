//! # 17.12: Respecting robots.txt
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a simplified robots.txt check. Use the rules in the groups for `User-agent: *`
//! only. A path is disallowed if the *longest* matching prefix rule is a `Disallow`; on a tie
//! `Allow` wins. An empty `Disallow:` has no effect. Ignore case in the field names, and ignore
//! comments (`#`).
//!
//! ## Hints
//!
//! 1. Split it in two: a parser that produces `(allow, prefix)` rules, and a function that
//!    queries them.
//! 2. Several `User-agent` lines in a row form *one* group. When does a new group begin?
//! 3. `max_by_key` with a tuple key can settle both the length and the tie.
//!
//! Check: `cargo ex 17 12`   Run `main`: `cargo ex run 17 12`

struct Robots {
    /// (is it an Allow rule?, path prefix)
    rules: Vec<(bool, String)>,
}

impl Robots {
    fn parse(text: &str) -> Self {
        todo!()
    }

    fn allowed(&self, path: &str) -> bool {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROBOTS: &str = "
        User-agent: BadBot
        Disallow: /

        user-agent: *   # everyone
        User-Agent: Other
        Disallow: /private
        Allow: /private/press
        Disallow: /tie
        Allow: /tie
        Disallow:

        User-agent: Third
        Disallow: /blog
        Sitemap: https://example.org/map.xml";
    #[test]
    fn checks() {
        let r = Robots::parse(ROBOTS);
        assert!(r.allowed("/"));
        assert!(!r.allowed("/private/x"));
        assert!(r.allowed("/private/press/1"));
        assert!(r.allowed("/tie"));
        assert!(r.allowed("/blog"));
        assert!(Robots::parse("").allowed("/x"));
    }
}
