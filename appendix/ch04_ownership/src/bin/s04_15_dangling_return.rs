//! # Answer 4.15: Returning a reference to a local
//!
//! ## Why
//!
//! `slug` is created here and dropped at the end, so a reference to it can't escape. Only
//! `'static` data or a borrow from an argument could be returned as `&str`. Newly created data
//! is returned by value, which is a cheap move of three words.

fn slugify(title: &str) -> String {
    let slug = title.trim().to_lowercase().replace(' ', "-");
    slug
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(slugify(" Hello Big World "), "hello-big-world");
    }
}
