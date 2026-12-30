//! # 3.13: mut self
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a small builder whose methods take `self` by value and return it, so calls can be
//! chained and the finished value can be bound immutably.
//!
//! ## Hints
//!
//! 1. `mut self` is a mutable binding to an owned value. The caller doesn't see the `mut`.
//! 2. Each method returns `Self`.
//!
//! Check: `cargo ex 3 13`   Run `main`: `cargo ex run 3 13`

#[derive(Debug, Default, PartialEq)]
struct Request {
    url: String,
    retries: u32,
    headers: Vec<(String, String)>,
}

impl Request {
    fn new(url: &str) -> Self {
        Request {
            url: url.to_string(),
            ..Default::default()
        }
    }

    fn retries(mut self, n: u32) -> Self {
        todo!()
    }

    /// May be called repeatedly to add several headers.
    fn header(mut self, key: &str, value: &str) -> Self {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains() {
        let r = Request::new("/a")
            .retries(3)
            .header("x", "1")
            .header("y", "2");
        assert_eq!(r.url, "/a");
        assert_eq!(r.retries, 3);
        assert_eq!(
            r.headers,
            [("x".into(), "1".into()), ("y".into(), "2".into())]
        );
    }
}
