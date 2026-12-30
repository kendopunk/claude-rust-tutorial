//! # 3.4: `let mut r = &x` versus `let r = &mut x`
//!
//! **Fix it: this file does not compile yet**
//!
//! `mut` is in the wrong places here. Move, add or remove `mut`s so both functions compile.
//! Don't change anything else.
//!
//! ## Hints
//!
//! 1. For each variable ask: do I point it at something else, or do I change what it points to?
//!
//! Check: `cargo ex 3 4`   Run `main`: `cargo ex run 3 4`

/// Changes the target through a reference.
fn bump() -> i32 {
    let count = 1;
    let mut r = &count;
    *r += 1;
    count
}

/// Re-points a reference as it goes.
fn longest<'a>(words: &[&'a str]) -> &'a str {
    let best: &mut str = "";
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
