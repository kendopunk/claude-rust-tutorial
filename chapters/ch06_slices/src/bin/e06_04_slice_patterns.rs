//! # 6.4: Matching on the shape of a slice
//!
//! **Implement: replace each `todo!()`**
//!
//! Use one `match` with slice patterns, and no `len()` or indexing:
//! - empty: `"nobody"`
//! - one: `"A"`
//! - two: `"A and B"`
//! - more: `"A, B and N others"`, where N is the number after the first two
//!
//! ## Hints
//!
//! 1. `[a, b]` matches exactly two elements. `..` matches the rest.
//! 2. You can bind the rest with `name @ ..`.
//!
//! Check: `cargo ex 6 4`   Run `main`: `cargo ex run 6 4`

fn liked_by(names: &[&str]) -> String {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn likes() {
        assert_eq!(liked_by(&[]), "nobody");
        assert_eq!(liked_by(&["Al"]), "Al");
        assert_eq!(liked_by(&["Al", "Bo"]), "Al and Bo");
        assert_eq!(liked_by(&["Al", "Bo", "Cy", "Di"]), "Al, Bo and 2 others");
    }
}
