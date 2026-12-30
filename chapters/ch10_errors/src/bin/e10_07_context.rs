//! # 10.7: Adding context to errors
//!
//! **Implement: replace each `todo!()`**
//!
//! "invalid digit found in string" helps nobody. Write an extension trait that adds a context
//! message to any `Result`, producing `"context: original"`. Then use it in `load` to report
//! the 1-based line number, as in `"line 2: invalid digit found in string"`.
//!
//! ## Hints
//!
//! 1. Implement your trait for every `Result<T, E>` where `E` can be displayed.
//! 2. Take a closure rather than a string so that nothing is formatted on success.
//!
//! Check: `cargo ex 10 7`   Run `main`: `cargo ex run 10 7`

use std::fmt::Display;

trait Context<T> {
    fn context<C: Display>(self, describe: impl FnOnce() -> C) -> Result<T, String>;
}

impl<T, E: Display> Context<T> for Result<T, E> {
    fn context<C: Display>(self, describe: impl FnOnce() -> C) -> Result<T, String> {
        todo!()
    }
}

/// Parses one integer per line.
fn load(text: &str) -> Result<Vec<i32>, String> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads() {
        assert_eq!(load("1\n2"), Ok(vec![1, 2]));
        assert_eq!(
            load("1\nx\ny"),
            Err("line 2: invalid digit found in string".into())
        );
    }
    #[test]
    fn lazy() {
        let ok: Result<i32, String> = Ok(1);
        assert_eq!(
            ok.context(|| -> &str { panic!("should not be called") }),
            Ok(1)
        );
    }
}
