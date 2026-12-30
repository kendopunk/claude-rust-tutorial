//! # Answer 11.14: Closures over any lifetime
//!
//! ## Why
//!
//! A lifetime parameter on `apply` is chosen by the caller and outlives the call, so no local
//! can satisfy it. `F: for<'a> Fn(&'a str) -> &'a str` says `f` must work for *any* lifetime.
//! Eliding (`Fn(&str) -> &str`) means the same.

fn apply<F>(input: &str, f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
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
