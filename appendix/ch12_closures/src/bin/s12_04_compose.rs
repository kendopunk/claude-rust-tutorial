//! # Answer 12.4: Function composition
//!
//! ## Why
//!
//! Everything is monomorphized, so a composed closure is as fast as writing `g(f(x))` by hand.
//! No boxing is needed, since each call to `compose` returns a single concrete type.

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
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
