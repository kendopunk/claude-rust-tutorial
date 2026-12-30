//! # 5.5: Annotating lifetimes
//!
//! **Fix it: this file does not compile yet**
//!
//! Annotate `longest` so it compiles, then annotate `first_or` as *permissively* as possible:
//! the result of `first_or` must not be tied to `label`.
//!
//! ## Hints
//!
//! 1. Lifetimes don't change how long anything lives; they state which inputs the output may
//!    borrow from.
//! 2. In `first_or`, which parameters can the returned reference come from?
//!
//! Check: `cargo ex 5 5`   Run `main`: `cargo ex run 5 5`

fn longest(a: &str, b: &str) -> &str {
    if b.len() > a.len() { b } else { a }
}

fn first_or(items: &[String], default: &str, label: &str) -> &str {
    println!("looking up {label}");
    items.first().map_or(default, |s| s.as_str())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_longest() {
        assert_eq!(longest("ab", "abc"), "abc");
        assert_eq!(longest("ab", "cd"), "ab");
    }
    #[test]
    fn label_can_be_short_lived() {
        let items = vec!["x".to_string()];
        let found = {
            let label = String::from("temporary");
            first_or(&items, "none", &label)
        };
        assert_eq!(found, "x");
        assert_eq!(first_or(&[], "none", ""), "none");
    }
}
