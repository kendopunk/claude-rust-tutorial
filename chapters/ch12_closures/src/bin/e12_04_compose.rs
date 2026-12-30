//! # 12.4: Function composition
//!
//! **Implement: replace each `todo!()`**
//!
//! `compose(f, g)` returns a function that applies `f` first, then `g`. All three types may
//! differ.
//!
//! ## Hints
//!
//! 1. Three type parameters for the values and two for the functions.
//! 2. Follow the types: f maps A to B, g maps B to C.
//!
//! Check: `cargo ex 12 4`   Run `main`: `cargo ex run 12 4`

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |_| todo!()
}

fn main() {
    let shout = compose(|s: &str| s.to_uppercase(), |s: String| s + "!");
    println!("{}", shout("hello"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes() {
        let len_squared = compose(|s: &str| s.len(), |n: usize| n * n);
        assert_eq!(len_squared("abc"), 9);
        let f = compose(compose(|x: i32| x + 1, |x| x * 2), |x| x.to_string());
        assert_eq!(f(4), "10");
    }
}
