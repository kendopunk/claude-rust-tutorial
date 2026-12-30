//! # Answer 8.3: Guards and @ bindings
//!
//! ## Why
//!
//! `n @ 200..=299` binds the value while testing it. A guard (`if`) adds an arbitrary
//! condition, and if it fails matching goes on with the next arm. Guards don't count towards
//! exhaustiveness.

fn describe(status: u16, retryable: &[u16]) -> String {
    match status {
        200 => "ok".to_string(),
        n @ 200..=299 => format!("success ({n})"),
        300..=399 => "redirect".to_string(),
        n @ 400..=499 if retryable.contains(&n) => format!("retry {n}"),
        n @ 400..=599 => format!("error {n}"),
        _ => "invalid".to_string(),
    }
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
