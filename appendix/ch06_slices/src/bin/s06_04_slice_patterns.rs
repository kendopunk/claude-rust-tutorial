//! # Answer 6.4: Matching on the shape of a slice
//!
//! ## Why
//!
//! Slice patterns match on length and contents together, and the compiler checks
//! exhaustiveness. `rest @ ..` binds a subslice, so it can still tell you its length.

fn liked_by(names: &[&str]) -> String {
    match names {
        [] => "nobody".to_string(),
        [a] => a.to_string(),
        [a, b] => format!("{a} and {b}"),
        [a, b, rest @ ..] => format!("{a}, {b} and {} others", rest.len()),
    }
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
