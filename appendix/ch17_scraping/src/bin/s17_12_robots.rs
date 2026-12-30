//! # Answer 17.12: Respecting robots.txt
//!
//! ## Why
//!
//! A `User-agent` line after a rule starts a new group, but directly after another `User-agent`
//! line it extends the current one. The key `(prefix.len(), allow)` handles ties because `true
//! > false`. The full standard, RFC 9309, adds wildcards and specific agents.

struct Robots {
    /// (is it an Allow rule?, path prefix)
    rules: Vec<(bool, String)>,
}

impl Robots {
    fn parse(text: &str) -> Self {
        let mut rules = vec![];
        let mut applies = false;
        let mut in_header = false;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("");
            let Some((field, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            match field.trim().to_ascii_lowercase().as_str() {
                "user-agent" => {
                    applies = (in_header && applies) || value == "*";
                    in_header = true;
                }
                kind @ ("allow" | "disallow") => {
                    in_header = false;
                    if applies && !value.is_empty() {
                        rules.push((kind == "allow", value.to_string()));
                    }
                }
                _ => {}
            }
        }
        Robots { rules }
    }

    fn allowed(&self, path: &str) -> bool {
        self.rules
            .iter()
            .filter(|(_, prefix)| path.starts_with(prefix.as_str()))
            .max_by_key(|(allow, prefix)| (prefix.len(), *allow))
            .is_none_or(|(allow, _)| *allow)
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
