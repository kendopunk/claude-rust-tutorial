//! # 4.14: Matching without consuming
//!
//! **Fix it: this file does not compile yet**
//!
//! The first `match` moves out of `nickname`. Fix it by changing the matching, without cloning
//! the option.
//!
//! ## Hints
//!
//! 1. What if you matched on a reference to the option?
//! 2. `Option::as_deref` turns `&Option<String>` into `Option<&str>`.
//!
//! Check: `cargo ex 4 14`   Run `main`: `cargo ex run 4 14`

fn greeting(nickname: Option<String>) -> (String, Option<String>) {
    let text = match nickname {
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
