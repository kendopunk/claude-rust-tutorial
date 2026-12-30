//! # 2.11: String versus &str
//!
//! **Fix it: this file does not compile yet**
//!
//! Both functions misuse string types. Fix them without changing the signatures.
//!
//! ## Hints
//!
//! 1. `+` for strings needs an owned value on one particular side.
//! 2. A string literal is a `&'static str`. What does the return type want?
//!
//! Check: `cargo ex 2 11`   Run `main`: `cargo ex run 2 11`

fn full_name(first: &str, last: &str) -> String {
    first + " " + last
}

fn or_anonymous(name: Option<String>) -> String {
    match name {
        Some(n) => n,
        None => "anonymous",
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins() {
        assert_eq!(full_name("Ada", "Lovelace"), "Ada Lovelace");
    }
    #[test]
    fn defaults() {
        assert_eq!(or_anonymous(None), "anonymous");
        assert_eq!(or_anonymous(Some("Bo".into())), "Bo");
    }
}
