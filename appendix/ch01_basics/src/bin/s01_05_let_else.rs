//! # Answer 1.5: Early exits with let-else
//!
//! ## Why
//!
//! `let ... else` binds names in the *enclosing* scope when the pattern matches and forces the
//! `else` branch to diverge (`return`, `break`, `continue`, `panic!`). That keeps the happy
//! path unindented. `?` would be just as good for the simple `Option` cases here.

fn parse_size(s: &str) -> Option<(u32, u32)> {
    let Some((w, h)) = s.split_once('x') else {
        return None;
    };
    let (Ok(w), Ok(h)) = (w.parse(), h.parse()) else {
        return None;
    };
    Some((w, h))
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good() {
        assert_eq!(parse_size("640x480"), Some((640, 480)));
    }
    #[test]
    fn bad() {
        for s in ["", "640", "x", "640x", "ax4", "1x2x3", "-1x5"] {
            assert_eq!(parse_size(s), None, "input {s:?}");
        }
    }
}
