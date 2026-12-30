//! # Answer 3.13: mut self
//!
//! ## Why
//!
//! `mut self` isn't part of the function's type; it only lets the body modify the value it now
//! owns. The caller ends up with an immutable `let request = ...`, which confines the mutation
//! to the construction phase.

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
        self.retries = n;
        self
    }

    /// May be called repeatedly to add several headers.
    fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.push((key.to_string(), value.to_string()));
        self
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
