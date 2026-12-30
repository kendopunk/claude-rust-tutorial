//! # 11.14: Closures over any lifetime
//!
//! **Fix it: this file does not compile yet**
//!
//! `apply` creates a string internally and passes it to `f`. The caller can't name a lifetime
//! for a string that doesn't exist yet. Fix the bound on `F`.
//!
//! ## Hints
//!
//! 1. With `<'a>` on the function, who chooses `'a`: the caller or `apply`?
//! 2. You need "for every lifetime". Or see what happens when you elide it.
//!
//! Check: `cargo ex 11 14`   Run `main`: `cargo ex run 11 14`

fn apply<'a, F>(input: &str, f: F) -> String
where
    F: Fn(&'a str) -> &'a str,
{
    let padded = format!("  {input}  ");
    f(&padded).to_string()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies() {
        assert_eq!(apply("hi", str::trim), "hi");
        assert_eq!(apply("hi", str::trim_start), "hi  ");
    }
}
