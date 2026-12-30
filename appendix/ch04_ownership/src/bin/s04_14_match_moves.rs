//! # Answer 4.14: Matching without consuming
//!
//! ## Why
//!
//! Matching a non-reference `Option<String>` with `Some(n)` moves the string into `n`. Matching
//! on `&nickname` makes `n` a `&String` (default binding modes). `as_deref()` gives
//! `Option<&str>`, which is often nicest because it can be combined with `unwrap_or`.

fn greeting(nickname: Option<String>) -> (String, Option<String>) {
    let text = match &nickname {
        Some(n) => format!("Hey {n}"),
        None => "Hello".to_string(),
    };
    (text, nickname)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets() {
        assert_eq!(
            greeting(Some("Bo".into())),
            ("Hey Bo".into(), Some("Bo".into()))
        );
        assert_eq!(greeting(None), ("Hello".into(), None));
    }
}
