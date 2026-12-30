//! # 8.3: Guards and @ bindings
//!
//! **Implement: replace each `todo!()`**
//!
//! Describe an HTTP status in one `match`:
//! - 200: `"ok"`
//! - any other 2xx: `"success (N)"`
//! - 3xx: `"redirect"`
//! - 4xx that is in `retryable`: `"retry N"`
//! - other 4xx and all 5xx: `"error N"`
//! - anything else: `"invalid"`
//!
//! ## Hints
//!
//! 1. `name @ range` tests and binds at once.
//! 2. Arms are tried from top to bottom, so put the specific ones first.
//!
//! Check: `cargo ex 8 3`   Run `main`: `cargo ex run 8 3`

fn describe(status: u16, retryable: &[u16]) -> String {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes() {
        let d = |s| describe(s, &[429, 503]);
        assert_eq!(d(200), "ok");
        assert_eq!(d(204), "success (204)");
        assert_eq!(d(301), "redirect");
        assert_eq!(d(429), "retry 429");
        assert_eq!(d(404), "error 404");
        assert_eq!(d(503), "error 503");
        assert_eq!(d(99), "invalid");
        assert_eq!(d(600), "invalid");
    }
}
