//! # 5.7: `&mut` moves too
//!
//! **Fix it: this file does not compile yet**
//!
//! `&mut T` isn't `Copy`, so it can be moved away like any other value. Fix `fill` with one
//! small change at the marked line.
//!
//! ## Hints
//!
//! 1. Passing `v` straight to a function works, but `let` with an inferred type moves it.
//! 2. What does `&mut *v` mean?
//!
//! Check: `cargo ex 5 7`   Run `main`: `cargo ex run 5 7`

fn fill(v: &mut Vec<i32>) -> usize {
    let alias = v; // <- change this line
    alias.push(1);
    alias.push(2);
    v.push(3);
    v.len()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills() {
        let mut v = vec![0];
        assert_eq!(fill(&mut v), 4);
        assert_eq!(v, [0, 1, 2, 3]);
    }
}
