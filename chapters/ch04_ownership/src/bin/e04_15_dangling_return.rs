//! # 4.15: Returning a reference to a local
//!
//! **Fix it: this file does not compile yet**
//!
//! The compiler suggests a `'static` lifetime here. That's a trap: decide what the function
//! should really return.
//!
//! ## Hints
//!
//! 1. Who owns the new string once the function has returned?
//!
//! Check: `cargo ex 4 15`   Run `main`: `cargo ex run 4 15`

fn slugify(title: &str) -> &'static str {
    let slug = title.trim().to_lowercase().replace(' ', "-");
    &slug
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
