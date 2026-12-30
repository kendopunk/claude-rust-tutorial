//! # Answer 3.4: `let mut r = &x` versus `let r = &mut x`
//!
//! ## Why
//!
//! `let mut r: &T` can be re-pointed but not written through. `let r: &mut T` can be written
//! through but not re-pointed. `bump` needs the second (plus a `mut` target), `longest` the
//! first.

/// Changes the target through a reference.
fn bump() -> i32 {
    let mut count = 1;
    let r = &mut count;
    *r += 1;
    count
}

/// Re-points a reference as it goes.
fn longest<'a>(words: &[&'a str]) -> &'a str {
    let mut best: &str = "";
    for w in words {
        if w.len() > best.len() {
            best = w;
        }
    }
    best
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bumps() {
        assert_eq!(bump(), 2);
    }
    #[test]
    fn finds_longest() {
        assert_eq!(longest(&["a", "ccc", "bb"]), "ccc");
    }
}
